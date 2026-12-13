import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from unittest.mock import patch

spec=importlib.util.spec_from_file_location('discovery',Path(__file__).parents[1]/'scripts/discover.py')
d=importlib.util.module_from_spec(spec);spec.loader.exec_module(d)


class DiscoveryTests(unittest.TestCase):
    def database(self):
        c=sqlite3.connect(':memory:')
        c.executescript('''CREATE TABLE candidates(id INTEGER PRIMARY KEY,url TEXT UNIQUE,title TEXT,source TEXT,status TEXT DEFAULT 'pending');
        CREATE TABLE candidate_details(candidate_id INTEGER PRIMARY KEY,data TEXT);
        CREATE TABLE checkpoints(source TEXT PRIMARY KEY,etag TEXT,modified TEXT,checked TEXT);
        CREATE TABLE source_events(source TEXT,status TEXT,detail TEXT);''')
        self.addCleanup(c.close)
        return c

    def test_feeds_and_entities(self):
        rss=b'<rss><channel><item><title>A flake trick</title><link>https://example.org/a#part</link></item></channel></rss>'
        self.assertEqual(list(d.feed_entries(rss)),[('A flake trick','https://example.org/a')])
        atom=b'<feed xmlns="http://www.w3.org/2005/Atom"><entry><title>Shell trick</title><link href="https://example.org/b"/></entry></feed>'
        self.assertEqual(list(d.feed_entries(atom)),[('Shell trick','https://example.org/b')])
        with self.assertRaises(ValueError):list(d.feed_entries(b'<!DOCTYPE rss><rss/>'))
        with self.assertRaises(ValueError):list(d.feed_entries(b'<html/>'))

    def test_checkpoint_duplicate_and_304(self):
        c=self.database();source={'id':'fixture','adapter':'feed','url':'https://example.org/feed','enabled':True,'license':'reference only'}
        config={'sources':[source],'user_agent':'fixture','min_interval_seconds':60}
        rss=b'<rss><channel><item><title>shell trick</title><link>https://example.org/a</link></item></channel></rss>'
        with patch.object(d,'robots_allowed',return_value=True),patch.object(d,'fetch',return_value=(200,{'ETag':'one'},rss)) as fetch:
            self.assertEqual(d.scan(c,config)[0]['new'],1)
            self.assertEqual(d.scan(c,config)[0]['status'],'interval-not-due')
            self.assertEqual(d.scan(c,config,force=True)[0]['duplicates'],1)
            self.assertEqual(fetch.call_count,2)
        with patch.object(d,'robots_allowed',return_value=True),patch.object(d,'fetch',return_value=(304,{},b'')):
            self.assertEqual(d.scan(c,config,force=True)[0]['status'],'not-modified')
        self.assertEqual(c.execute('SELECT etag FROM checkpoints').fetchone()[0],'one')
        self.assertEqual(c.execute('SELECT status FROM candidates').fetchone()[0],'pending')
        self.assertIsNone(json.loads(c.execute('SELECT data FROM candidate_details').fetchone()[0])['example'])

    def test_failure_does_not_advance_checkpoint(self):
        c=self.database();config={'sources':[{'id':'fixture','adapter':'feed','url':'https://example.org/feed','enabled':True,'license':'reference'}],'user_agent':'fixture','min_interval_seconds':60}
        with patch.object(d,'robots_allowed',return_value=True),patch.object(d,'fetch',return_value=(429,{},b'')):
            self.assertEqual(d.scan(c,config)[0]['status'],'attention')
        self.assertEqual(c.execute('SELECT count(*) FROM checkpoints').fetchone()[0],0)

    def test_private_dns_rejected_before_connection(self):
        with patch.object(d.socket,'getaddrinfo',return_value=[(2,1,6,'',('127.0.0.1',443))]),patch.object(d,'PinnedHTTPS') as conn:
            with self.assertRaises(ValueError):d.fetch('https://example.org/','test')
            conn.assert_not_called()
        for value in ['file:///etc/passwd','https://user:pass@example.org/']:
            with self.assertRaises(ValueError):d.canonical(value)

    def test_local_scan_is_incremental_and_never_copies_values(self):
        with tempfile.TemporaryDirectory() as t:
            root=Path(t)/'source';root.mkdir();private=Path(t)/'private'
            (root/'example.nix').write_text('StateDirectory = "private-identifier";\nProtectSystem = "strict";')
            (root/'leak.nix').symlink_to('/etc/passwd')
            self.assertEqual(d.scan_local([str(root)],private)['changed_files'],1)
            self.assertEqual(d.scan_local([str(root)],private)['changed_files'],0)
            self.assertNotIn('private-identifier',(private/'local-scan.json').read_text())
            self.assertEqual(private.stat().st_mode & 0o777,0o700)


if __name__=='__main__':unittest.main()
