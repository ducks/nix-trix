#!/usr/bin/env python3
"""Public-only scheduled discovery. Never opens the local operational database."""
import argparse
import html
import json
from pathlib import Path
import sqlite3
import sys
import tomllib

import discover

TABLES = {
    'candidates': ('id', 'url', 'title', 'source', 'status', 'created'),
    'candidate_details': ('candidate_id', 'data'),
    'checkpoints': ('source', 'etag', 'modified', 'checked'),
    'source_events': ('id', 'source', 'status', 'detail', 'created'),
}


def restore(conn, path):
    if not path.exists():
        return
    data = json.loads(path.read_text())
    if data.get('version') != 1 or set(data.get('tables', {})) != set(TABLES):
        raise ValueError('unsupported discovery state; refusing to reset checkpoints')
    with conn:
        for table, columns in TABLES.items():
            conn.executemany(
                f"INSERT INTO {table} ({','.join(columns)}) VALUES ({','.join('?' for _ in columns)})",
                data['tables'][table],
            )


def snapshot(conn):
    # Retain the deduplication ledger; bound the diagnostic history.
    conn.execute('DELETE FROM source_events WHERE id NOT IN (SELECT id FROM source_events ORDER BY id DESC LIMIT 200)')
    return {'version': 1, 'tables': {
        table: conn.execute(f"SELECT {','.join(columns)} FROM {table} ORDER BY 1").fetchall()
        for table, columns in TABLES.items()
    }}


def safe(value):
    # HTML text prevents Markdown, mention and workflow-command injection in summaries.
    value = ''.join(c for c in str(value) if c.isprintable())
    return html.escape(value).replace('@', '&#64;').replace('`', '&#96;')


def run(state, output, config):
    output.mkdir(parents=True, exist_ok=True)
    with sqlite3.connect(':memory:') as conn:
        conn.executescript((Path(__file__).parents[1] / 'migrations/001.sql').read_text())
        restore(conn, state)
        before = conn.execute('SELECT coalesce(max(id),0) FROM candidates').fetchone()[0]
        results = discover.scan(conn, config)
        new = conn.execute('SELECT id,title,url,source FROM candidates WHERE id>? ORDER BY id', (before,)).fetchall()
        duplicates = conn.execute('SELECT lower(trim(title)),group_concat(id) FROM candidates GROUP BY lower(trim(title)) HAVING count(*)>1').fetchall()
        counts = conn.execute('SELECT status,count(*) FROM candidates GROUP BY status').fetchall()
        report = {'sources': results, 'new_candidates': new, 'possible_title_duplicates': duplicates, 'queue': counts}
        (output / 'state.json').write_text(json.dumps(snapshot(conn), indent=2) + '\n')
        (output / 'digest.json').write_text(json.dumps(report, indent=2) + '\n')
        lines = ['# Discovery digest', '', 'Public source leads only. No recipes published, code executed, or validation claimed.', '',
                 f'{len(new)} new candidates. Queue: ' + ', '.join(f'{count} {safe(status)}' for status, count in counts), '',
                 '<table><tr><th>Source</th><th>Status</th><th>New</th><th>Seen before</th></tr>']
        for result in results:
            lines.append('<tr>' + ''.join(f'<td>{safe(result.get(k, ""))}</td>' for k in ('source', 'status', 'new', 'duplicates')) + '</tr>')
        lines += ['</table>', '', '## New leads', '', '<table><tr><th>ID</th><th>Title</th><th>Source URL</th></tr>']
        for ident, title, url, source in new:
            lines.append(f'<tr><td>{ident}</td><td>{safe(title)}</td><td>{safe(url)}</td></tr>')
        lines += ['</table>', '', '## Sources requiring attention', '', '<pre>']
        lines.extend(safe(r['source'] + ': ' + r['detail']) for r in results if r['status'] == 'attention')
        lines += ['</pre>', '', f'{len(duplicates)} possible matching-title groups; see digest.json. URL duplicates are skipped.', '',
                  'Validation is a separate editorial step; this job does not run examples.']
        (output / 'digest.md').write_text('\n'.join(lines) + '\n')
    return any(r['status'] == 'attention' for r in results)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--state', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--sources', type=Path, default=Path('config/sources.toml'))
    args = parser.parse_args()
    sys.exit(int(run(args.state, args.output, tomllib.loads(args.sources.read_text()))))


if __name__ == '__main__':
    main()
