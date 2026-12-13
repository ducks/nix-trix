import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parents[1] / 'scripts'))
import discovery_daily as daily


class DailyTests(unittest.TestCase):
    def config(self):
        return {'user_agent': 'test', 'min_interval_seconds': 60, 'sources': [
            {'id': name, 'adapter': 'feed', 'url': f'https://example.org/{name}',
             'enabled': True, 'license': 'reference only'} for name in ('guides', 'links')]}

    def test_restart_deduplicates_and_preserves_partial_progress(self):
        rss = b'<rss><channel><item><title>A trick</title><link>https://example.org/trick</link></item></channel></rss>'
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / 'out'
            state = output / 'state.json'
            with patch.object(daily.discover, 'robots_allowed', return_value=True), patch.object(
                daily.discover, 'fetch', side_effect=[(200, {'ETag': 'v1'}, rss), (429, {}, b'')]
            ):
                self.assertTrue(daily.run(state, output, self.config()))
            data = json.loads(state.read_text())
            self.assertEqual(len(data['tables']['candidates']), 1)
            self.assertEqual(len(data['tables']['checkpoints']), 1)
            with patch.object(daily.discover, 'robots_allowed', return_value=True), patch.object(
                daily.discover, 'fetch', return_value=(200, {}, rss)
            ) as fetch:
                self.assertFalse(daily.run(state, output, self.config()))
                self.assertEqual(fetch.call_count, 1)  # successful source not re-fetched
            report = json.loads((output / 'digest.json').read_text())
            self.assertEqual(report['new_candidates'], [])
            self.assertEqual(report['sources'][1]['duplicates'], 1)
            self.assertEqual(json.loads(state.read_text())['tables']['candidates'][0][4], 'pending')

    def test_corrupt_state_fails_before_fetch_and_is_not_overwritten(self):
        with tempfile.TemporaryDirectory() as tmp:
            state = Path(tmp) / 'state.json'
            state.write_text('{"version":99}')
            with patch.object(daily.discover, 'fetch') as fetch:
                with self.assertRaises(ValueError):
                    daily.run(state, Path(tmp), self.config())
                fetch.assert_not_called()
            self.assertEqual(state.read_text(), '{"version":99}')

    def test_summary_escapes_untrusted_text(self):
        self.assertEqual(daily.safe('<script> @all `code`\n'), '&lt;script&gt; &#64;all &#96;code&#96;')


if __name__ == '__main__':
    unittest.main()
