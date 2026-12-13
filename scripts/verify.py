#!/usr/bin/env python3
"""Linux isolated syntax/evaluation/shell checks; no host fallback."""
import argparse
import datetime as dt
import hashlib
import json
import os
from pathlib import Path
import resource
import shutil
import signal
import sqlite3
import subprocess
import tempfile
import tomllib


def closure(path):
    # Read package references only; never expose the complete host store.
    conn = sqlite3.connect('file:/nix/var/nix/db/db.sqlite?mode=ro', uri=True)
    rows = conn.execute('WITH RECURSIVE closure(id) AS (SELECT id FROM ValidPaths WHERE path=? UNION SELECT Refs.reference FROM Refs JOIN closure ON Refs.referrer=closure.id) SELECT path FROM ValidPaths JOIN closure ON ValidPaths.id=closure.id', (str(path),)).fetchall()
    conn.close()
    if not rows: raise ValueError('Nix executable has no registered closure')
    return [row[0] for row in rows]


def limits():
    resource.setrlimit(resource.RLIMIT_CPU, (30, 30))
    resource.setrlimit(resource.RLIMIT_AS, (2 * 1024**3, 2 * 1024**3))
    resource.setrlimit(resource.RLIMIT_FSIZE, (4 * 1024**2, 4 * 1024**2))
    resource.setrlimit(resource.RLIMIT_NOFILE, (128, 128))


def isolated(recipe, command, mounts=()):
    bwrap = shutil.which('bwrap')
    if not bwrap: raise RuntimeError('bubblewrap unavailable; refusing host execution')
    args = [bwrap, '--unshare-all', '--die-with-parent', '--new-session', '--cap-drop', 'ALL',
            '--clearenv', '--setenv', 'HOME', '/tmp/home', '--setenv', 'PATH', '/usr/bin:/bin',
            '--setenv', 'NIX_REMOTE', 'dummy://', '--setenv', 'NIX_CONFIG', 'build-users-group =\nexperimental-features = nix-command flakes\n',
            '--proc', '/proc', '--dev', '/dev', '--tmpfs', '/tmp', '--dir', '/tmp/home',
            '--dir', '/nix/store', '--dir', '/nix/var/nix', '--dir', '/etc',
            '--ro-bind', str(recipe), '/recipe', '--chdir', '/tmp']
    # Standard runtime files, not /etc, /home, /run, /root or daemon sockets.
    for path in ('/usr', '/bin', '/lib', '/lib64'):
        if Path(path).exists(): args += ['--ro-bind', path, path]
    for path in mounts: args += ['--ro-bind', str(path), str(path)]
    args += ['--', '/usr/bin/prlimit', '--nproc=64', '--', *command]
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen(args, stdout=log, stderr=log, start_new_session=True,
                                preexec_fn=limits, env={'PATH': os.defpath})
        try:
            code = proc.wait(timeout=45)
        except subprocess.TimeoutExpired:
            os.killpg(proc.pid, signal.SIGKILL); proc.wait(); code = 124
        log.seek(0)
        return code, log.read(65536).decode('utf-8', errors='replace')


def fingerprint(recipe, meta):
    digest = hashlib.sha256()
    for name in ['metadata.toml', 'README.md', meta['example'], meta.get('test')]:
        data = (recipe / name).read_bytes() if name else b''
        digest.update(len(data).to_bytes(8, 'big')); digest.update(data)
    return digest.hexdigest()


def verify(recipe, mode, nixpkgs=None):
    meta = tomllib.loads((recipe/'metadata.toml').read_text())
    # Snapshot all inputs to avoid editing the content after its evidence hash.
    for name in ['metadata.toml', 'README.md', meta['example'], meta.get('test')]:
        if name and (Path(name).name != name or (recipe/name).is_symlink() or (recipe/name).stat().st_size > 262144):
            raise ValueError('unsafe recipe file')
    with tempfile.TemporaryDirectory(prefix='nix-trix-check-') as temp:
        snapshot = Path(temp)
        for name in ['metadata.toml', 'README.md', meta['example'], meta.get('test')]:
            if name: shutil.copyfile(recipe/name, snapshot/name)
        content_hash = fingerprint(snapshot, meta)
        mounts = []; environment = 'bubblewrap; Linux; no network; 45s; 2GiB address space; 64 processes'
        if mode in ('parse', 'eval'):
            exe = Path(shutil.which('nix-instantiate') or '/missing').resolve(strict=True).parent / 'nix-instantiate'
            store = Path('/').joinpath(*exe.parts[1:4])
            mounts = closure(store)
            environment += '; ' + store.name
            if nixpkgs:
                nixpkgs = Path(nixpkgs).resolve(strict=True)
                if not str(nixpkgs).startswith('/nix/store/') or not (nixpkgs/'pkgs').is_dir():
                    raise ValueError('Nixpkgs must be a reviewed store source path')
                mounts += [str(nixpkgs)]; environment += '; nixpkgs-source=' + nixpkgs.name
            if mode == 'parse':
                if not meta['example'].endswith('.nix'): raise ValueError('parse requires a Nix example')
                command = [str(exe), '--parse', '/recipe/'+meta['example']]
                status = 'Untested'; summary = 'Syntax parsing passed. Evaluation, build and runtime behavior were not checked.'
            else:
                if not meta.get('test', '').endswith('.nix'): raise ValueError('eval requires test.nix containing boolean assertions')
                command = [str(exe), '--eval', '--strict', '--json']
                if nixpkgs: command += ['-I', 'nixpkgs='+str(nixpkgs)]
                command += ['/recipe/'+meta['test']]
                status = 'Evaluation passed'; summary = 'The assertions in test.nix evaluated to true. Runtime behavior was not checked.'
        elif mode == 'shell':
            if not meta.get('test', '').endswith('.sh'): raise ValueError('shell requires an explicit test.sh')
            command = ['/usr/bin/bash', '/recipe/'+meta['test']]
            status = 'Verified'; summary = 'The isolated test.sh assertions passed; scope is limited to that test.'
        else:
            raise ValueError('unsupported runner mode')
        code, log = isolated(snapshot, command, mounts)
        if log.startswith('bwrap:'):
            status = 'Untested'; summary = 'Runner unavailable: '+log.strip()[:180]+'; no recipe code ran.'
        elif code or (mode == 'eval' and not log.rstrip().endswith('true')):
            status = 'Failed'; summary = f'{mode} check failed (exit {code}); see private runner log.'
        return {'status': status, 'method': mode, 'checked_at': dt.datetime.now(dt.timezone.utc).isoformat(),
                'content_hash': content_hash, 'environment': environment, 'summary': summary}, log


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('slug', nargs='?'); p.add_argument('--all', action='store_true'); p.add_argument('--stale', action='store_true')
    p.add_argument('--mode', choices=['parse', 'eval', 'shell'], default=None)
    p.add_argument('--site', default='config/site.toml'); p.add_argument('--nixpkgs'); p.add_argument('--record', action='store_true')
    args = p.parse_args()
    if not (args.slug or args.all or args.stale): p.error('provide slug, --all or --stale')
    config = tomllib.loads(Path(args.site).read_text()); root = Path(config['content']).resolve()
    conn = sqlite3.connect(config['database'])
    recipes = [root/args.slug] if args.slug else sorted(root.iterdir()); failures = 0
    for recipe in recipes:
        if not recipe.is_dir() or recipe.is_symlink() or recipe.parent != root: raise ValueError('invalid recipe directory')
        meta = tomllib.loads((recipe/'metadata.toml').read_text())
        mode = args.mode or 'parse'
        if args.stale:
            prior = conn.execute('SELECT data FROM validations WHERE slug=? ORDER BY id DESC LIMIT 1', (recipe.name,)).fetchone()
            if prior:
                data = json.loads(prior[0]); age = dt.datetime.now(dt.timezone.utc)-dt.datetime.fromisoformat(data['checked_at'])
                if data['content_hash'] == fingerprint(recipe, meta) and age.days < config['stale_days']: continue
                mode = args.mode or data['method']
        if mode == 'parse' and not meta['example'].endswith('.nix'): continue
        evidence, log = verify(recipe, mode, args.nixpkgs)
        out = Path('var/validation');out.mkdir(parents=True, exist_ok=True, mode=0o700)
        (out/(recipe.name+'.json')).write_text(json.dumps(evidence, indent=2))
        # Logs may be adversarial; not rendered by the website.
        (out/(recipe.name+'.log')).write_text(log)
        print(recipe.name+': '+evidence['status']+' — '+evidence['summary'])
        failures += evidence['status'] == 'Failed' or evidence['summary'].startswith('Runner unavailable:')
        if args.record:
            current = conn.execute('SELECT data FROM recipes WHERE slug=?', (recipe.name,)).fetchone()
            if not current or json.loads(current[0])['content_hash'] != evidence['content_hash']:
                raise ValueError('index differs from checked content; reindex before recording')
            with conn: conn.execute('INSERT INTO validations(slug,data) VALUES (?,?)', (recipe.name, json.dumps(evidence)))
    raise SystemExit(bool(failures))


if __name__ == '__main__': main()
