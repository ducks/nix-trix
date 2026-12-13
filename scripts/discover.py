#!/usr/bin/env python3
"""Bounded structured discovery. No execution, HTML extraction or model calls."""
import argparse
import datetime as dt
import hashlib
import http.client
import ipaddress
import json
import os
from pathlib import Path
import re
import socket
import sqlite3
import ssl
import sys
import tomllib
import urllib.parse
import urllib.robotparser
import xml.etree.ElementTree as ET

MAX_BODY = 1_000_000


def canonical(url):
    u = urllib.parse.urlsplit(url)
    if u.scheme not in ('https', 'http') or not u.hostname or u.username or u.password or len(url) > 2048:
        raise ValueError('invalid public URL')
    return urllib.parse.urlunsplit((u.scheme.lower(), u.netloc.lower(), u.path or '/', u.query, ''))


class PinnedHTTPS(http.client.HTTPSConnection):
    def __init__(self, host, address):
        super().__init__(host, timeout=15, context=ssl.create_default_context())
        self.address = address

    def connect(self):
        sock = socket.create_connection((self.address, 443), self.timeout)
        self.sock = self._context.wrap_socket(sock, server_hostname=self.host)


def fetch(url, agent, headers=None):
    """Reject redirects and pin a validated public IP to prevent DNS rebinding."""
    u = urllib.parse.urlsplit(canonical(url))
    if u.scheme != 'https' or u.port not in (None, 443):
        raise ValueError('discovery requires HTTPS on port 443')
    addresses = sorted({r[4][0] for r in socket.getaddrinfo(u.hostname, 443, type=socket.SOCK_STREAM)})
    if not addresses or any(not ipaddress.ip_address(a).is_global for a in addresses):
        raise ValueError('non-public source address')
    conn = PinnedHTTPS(u.hostname, addresses[0])
    try:
        conn.request('GET', urllib.parse.urlunsplit(('', '', u.path or '/', u.query, '')),
                     headers={'User-Agent': agent, 'Accept-Encoding': 'identity', **(headers or {})})
        response = conn.getresponse()
        body = response.read(MAX_BODY + 1)
        if len(body) > MAX_BODY:
            raise ValueError('source exceeds body limit')
        if 300 <= response.status < 400 and response.status != 304:
            raise ValueError('redirect requires an explicit source configuration update')
        return response.status, dict(response.getheaders()), body
    finally:
        conn.close()


def robots_allowed(url, agent):
    u = urllib.parse.urlsplit(url)
    robots = urllib.parse.urlunsplit((u.scheme, u.netloc, '/robots.txt', '', ''))
    code, _, body = fetch(robots, agent)
    if code == 404:
        return True
    if code != 200:
        raise ValueError(f'robots unavailable: HTTP {code}; source deferred')
    parser = urllib.robotparser.RobotFileParser()
    parser.parse(body.decode('utf-8', errors='replace').splitlines())
    delay = parser.crawl_delay(agent) or parser.crawl_delay('*') or 1
    rate = parser.request_rate(agent) or parser.request_rate('*')
    if rate:
        delay = max(delay, rate.seconds / rate.requests)
    # One robots request and one feed request, bounded to a 60-second source budget.
    if delay > 30:
        raise ValueError('robots delay exceeds this runner budget; configure a dedicated adapter')
    import time
    time.sleep(max(1, delay))
    return parser.can_fetch(agent, url)


def feed_entries(body):
    if re.search(br'<!\s*(DOCTYPE|ENTITY)', body, re.I):
        raise ValueError('XML entities and DTDs are not accepted')
    root = ET.fromstring(body)
    if root.tag == 'rss':
        entries = root.findall('./channel/item')
        for item in entries[:100]:
            title, url = item.findtext('title', ''), item.findtext('link', '')
            if title.strip() and url:
                yield title.strip()[:240], canonical(url)
    elif root.tag == '{http://www.w3.org/2005/Atom}feed':
        ns = {'a': 'http://www.w3.org/2005/Atom'}
        for item in root.findall('a:entry', ns)[:100]:
            title = ''.join(item.find('a:title', ns).itertext()) if item.find('a:title', ns) is not None else ''
            links = [l for l in item.findall('a:link', ns) if l.get('rel', 'alternate') == 'alternate']
            if title.strip() and links:
                yield title.strip()[:240], canonical(links[0].get('href', ''))
    else:
        raise ValueError('expected RSS 2.0 or Atom 1.0')


def discourse_entries(body):
    data = json.loads(body)
    for topic in data['topic_list']['topics'][:100]:
        yield str(topic['title'])[:240], str(int(topic['id']))


ADAPTERS = {'feed': feed_entries, 'discourse': discourse_entries}


def classify(title):
    # Suggestions are editorial hints, never asserted facts or generated examples.
    lower = title.casefold()
    tags = [word for word in ('flakes', 'systemd', 'shell', 'sqlite', 'remote', 'testing', 'build', 'overlay') if word in lower]
    return {'suggested_tags': tags, 'difficulty': 'unassigned', 'category': 'unassigned',
            'problem': None, 'example': None, 'validation_plan': None,
            'review_required': ['technique', 'duplicate', 'attribution', 'license', 'example', 'validation']}


def ingest(conn, source, entries):
    new = duplicate = 0
    for title, url in entries:
        cursor = conn.execute('INSERT OR IGNORE INTO candidates(url,title,source) VALUES (?,?,?)', (url, title, source['id']))
        if cursor.rowcount:
            detail = classify(title)
            detail.update({'source_license': source['license'], 'attribution': url, 'extraction': 'title-only; untrusted'})
            conn.execute('INSERT INTO candidate_details(candidate_id,data) VALUES (?,?)', (cursor.lastrowid, json.dumps(detail)))
            new += 1
        else:
            duplicate += 1
    return {'new': new, 'duplicates': duplicate}


def scan(conn, config, force=False):
    digest = []
    now = dt.datetime.now(dt.timezone.utc)
    for source in config['sources']:
        if not source.get('enabled', False):
            continue
        checkpoint = conn.execute('SELECT etag,modified,checked FROM checkpoints WHERE source=?', (source['id'],)).fetchone()
        if checkpoint and not force and (now - dt.datetime.fromisoformat(checkpoint[2])).total_seconds() < max(60, config['min_interval_seconds']):
            digest.append({'source': source['id'], 'status': 'interval-not-due'})
            continue
        try:
            url = canonical(source['url'])
            if not robots_allowed(url, config['user_agent']):
                raise ValueError('robots disallows source')
            headers = {}
            if checkpoint:
                if checkpoint[0]: headers['If-None-Match'] = checkpoint[0]
                if checkpoint[1]: headers['If-Modified-Since'] = checkpoint[1]
            code, response, body = fetch(url, config['user_agent'], headers)
            if code not in (200, 304):
                raise ValueError(f'HTTP {code}; no checkpoint advanced')
            with conn:
                counts = {'new': 0, 'duplicates': 0}
                if code == 200:
                    entries = list(ADAPTERS[source['adapter']](body))
                    if source['adapter'] == 'discourse':
                        origin = urllib.parse.urlsplit(url)
                        entries = [(title, f'{origin.scheme}://{origin.netloc}/t/{topic}') for title, topic in entries]
                    counts = ingest(conn, source, entries)
                lower = {k.lower(): v for k, v in response.items()}
                conn.execute('INSERT OR REPLACE INTO checkpoints VALUES (?,?,?,?)', (source['id'], lower.get('etag', checkpoint[0] if checkpoint else None), lower.get('last-modified', checkpoint[1] if checkpoint else None), now.isoformat()))
                entry = {'source': source['id'], 'status': 'not-modified' if code == 304 else 'ok', **counts}
                conn.execute('INSERT INTO source_events(source,status,detail) VALUES (?,?,?)', (source['id'], entry['status'], json.dumps(counts)))
            digest.append(entry)
        except (ValueError, OSError, KeyError, ET.ParseError, http.client.HTTPException) as error:
            entry = {'source': source['id'], 'status': 'attention', 'detail': str(error)[:400]}
            with conn:
                conn.execute('INSERT INTO source_events(source,status,detail) VALUES (?,?,?)', (source['id'], 'attention', entry['detail']))
            digest.append(entry)
    return digest


PATTERNS = {'sqlite-before-restic': ('.backup', 'backupPrepareCommand'),
            'sandbox-writable-state': ('StateDirectory', 'ProtectSystem'),
            'shared-flake-inputs': ('follows',), 'development-shell': ('mkShell',),
            'distributed-builds': ('buildMachines',), 'impermanence': ('environment.persistence',),
            'custom-packages': ('overrideAttrs',), 'inference': ('services.ollama',)}


def scan_local(roots, output):
    """Only filenames, hashes, pattern names and line numbers leave the scanner."""
    output.mkdir(parents=True, exist_ok=True, mode=0o700)
    if output.is_symlink(): raise ValueError('private output must not be a symlink')
    output.chmod(0o700)
    previous_file = output / 'local-scan.json'
    if previous_file.is_symlink(): raise ValueError('private report must not be a symlink')
    previous = json.loads(previous_file.read_text()) if previous_file.exists() else {}
    current = {}; changed = 0
    for root in roots:
        root = Path(root).expanduser().resolve(strict=True)
        for base, dirs, files in os.walk(root, followlinks=False):
            dirs[:] = [d for d in dirs if d not in ('.git', 'target', 'node_modules', '.direnv') and not Path(base, d).is_symlink()]
            for name in files:
                p = Path(base, name)
                if not name.endswith('.nix') or p.is_symlink() or p.stat().st_size > MAX_BODY: continue
                raw = p.read_bytes(); fingerprint = hashlib.sha256(raw).hexdigest(); key = str(p)
                if previous.get(key, {}).get('hash') == fingerprint:
                    current[key] = previous[key]; continue
                changed += 1
                lines = raw.decode('utf-8', errors='replace').splitlines()
                hits = {label: [i + 1 for i, line in enumerate(lines) if any(term in line for term in terms)] for label, terms in PATTERNS.items()}
                current[key] = {'hash': fingerprint, 'candidates': {k: v for k, v in hits.items() if v}, 'privacy_review_required': True}
    temp = output / 'local-scan.tmp'
    fd = os.open(temp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, 'w') as f: json.dump(current, f, indent=2)
    temp.replace(previous_file)
    return {'files': len(current), 'changed_files': changed, 'private_report': str(previous_file)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['scan', 'local', 'digest', 'duplicates'])
    parser.add_argument('--site', default='config/site.toml')
    parser.add_argument('--sources', default='config/sources.toml')
    parser.add_argument('--root', action='append', default=[])
    parser.add_argument('--private-output', type=Path, default=Path.home()/'.local/state/nix-trix')
    args = parser.parse_args()
    if args.command == 'local':
        if not args.root: parser.error('local scanning requires one or more --root paths')
        print(json.dumps(scan_local(args.root, args.private_output), indent=2)); return
    site = tomllib.loads(Path(args.site).read_text())
    conn = sqlite3.connect(site['database'])
    conn.execute('CREATE TABLE IF NOT EXISTS candidate_details(candidate_id INTEGER PRIMARY KEY REFERENCES candidates(id),data TEXT NOT NULL)')
    if args.command == 'scan':
        result = scan(conn, tomllib.loads(Path(args.sources).read_text()))
        print(json.dumps(result, indent=2))
        if any(r['status'] == 'attention' for r in result): sys.exit(1)
    elif args.command == 'duplicates':
        # Exact normalized titles supplement canonical URL uniqueness. Human review
        # decides semantic overlap; no content is automatically discarded.
        rows = conn.execute('SELECT lower(trim(title)),group_concat(id),count(*) FROM candidates GROUP BY lower(trim(title)) HAVING count(*)>1').fetchall()
        print(json.dumps({'possible_title_duplicates': rows}, indent=2))
    else:
        print(json.dumps({'queue': conn.execute('SELECT status,count(*) FROM candidates GROUP BY status').fetchall(),
                          'sources': conn.execute('SELECT source,status,detail,created FROM source_events ORDER BY id DESC LIMIT 30').fetchall(),
                          'failed_validations': conn.execute("SELECT slug,data FROM validations WHERE json_extract(data,'$.status')='Failed' ORDER BY id DESC LIMIT 20").fetchall()}, indent=2))


if __name__ == '__main__':
    main()
