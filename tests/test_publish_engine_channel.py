import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('channels', Path(__file__).resolve().parents[1] / 'scripts/publish_engine_channel.py')
channels = importlib.util.module_from_spec(spec)
spec.loader.exec_module(channels)


class Channels(unittest.TestCase):
    def test_new_game_publication_has_its_own_pointer(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ('manifest-stable-v1.json', 'manifest-test-v1.json', 'manifest-v1.json'):
                (root / name).write_text(name)
            source = self.release(root)
            channels.promote(root, source, 'new-game')
            self.assertEqual((root / 'manifest-new-game-v1.json').read_bytes(), source.read_bytes())
            for name in ('manifest-stable-v1.json', 'manifest-test-v1.json', 'manifest-v1.json'):
                self.assertEqual((root / name).read_text(), name)

    def test_test_publication_cannot_move_stable_or_legacy(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'manifest-stable-v1.json').write_bytes(b'stable')
            (root / 'manifest-v1.json').write_bytes(b'stable')
            source = self.release(root)
            channels.promote(root, source, 'test')
            self.assertEqual((root / 'manifest-test-v1.json').read_bytes(), source.read_bytes())
            self.assertEqual((root / 'manifest-stable-v1.json').read_bytes(), b'stable')
            self.assertEqual((root / 'manifest-v1.json').read_bytes(), b'stable')

    def release(self, root, entry='zero-mandate'):
        payload = root / 'releases/test/bin/game'
        payload.parent.mkdir(parents=True)
        payload.write_bytes(b'engine')
        source = root / 'candidate.json'
        source.write_text(json.dumps({'schema_version': 1, 'release': {'version': 'test', 'entrypoints': {'linux-x86_64': entry}, 'files': [
            {'path': entry, 'executable': True, 'platform': 'linux-x86_64', 'url': 'releases/test/bin/game', 'size': 6, 'sha256': channels.sha(b'engine')}
        ]}}))
        return source

    def test_legacy_promotion_is_guarded_and_updates_original_alias(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder);source = self.release(root, 'shadow-game')
            (root / 'manifest-v1.json').write_bytes(b'old')
            with self.assertRaises(ValueError):
                channels.promote(root, source, 'legacy')
            self.assertFalse((root / 'manifest-legacy-v1.json').exists())
            channels.promote(root, source, 'legacy', legacy_expected=channels.sha(b'old'))
            self.assertEqual((root / 'manifest-v1.json').read_bytes(), source.read_bytes())
            self.assertEqual((root / 'manifest-legacy-v1.json').read_bytes(), source.read_bytes())
            with self.assertRaises(ValueError):
                channels.promote(root, source, 'legacy', expected='0' * 64, legacy_expected=channels.sha(source.read_bytes()))

    def test_prod_starts_empty_and_never_overwrites_legacy(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'manifest-v1.json').write_bytes(b'legacy')
            candidate = root / 'empty.json'
            candidate.write_text(json.dumps(dict(schema_version=1, release=None)))
            for channel in ('legacy', 'test'):
                with self.assertRaises(ValueError):
                    channels.promote(root, candidate, channel)
            channels.promote(root, candidate, 'prod')
            self.assertEqual((root / 'manifest-prod-v1.json').read_bytes(), candidate.read_bytes())
            self.assertEqual((root / 'manifest-v1.json').read_bytes(), b'legacy')

    def test_reject_wrong_product(self):
        for channel, entry in [('legacy', 'zero-mandate'), ('test', 'shadow-game'), ('prod', 'shadow-game')]:
            with tempfile.TemporaryDirectory() as folder:
                root = Path(folder)
                with self.assertRaises(ValueError):
                    channels.promote(root, self.release(root, entry), channel)

    def test_changed_payload_does_not_publish(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder);source = self.release(root)
            (root / 'releases/test/bin/game').write_bytes(b'broken')
            with self.assertRaises(ValueError):channels.promote(root, source, 'test')
            self.assertFalse((root / 'manifest-test-v1.json').exists())

    def test_test_promotion_refreshes_marked_pages_from_entrypoints(self):
        with tempfile.TemporaryDirectory() as folder:
            public = Path(folder)
            root = public / 'updates'
            root.mkdir()
            pages = [public / path for path in channels.TEST_PAGES]
            for path in pages:
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_bytes(b'prefix<span data-zm="version">old</span><span data-zm="platforms">old</span>suffix')
            source = self.release(root)
            channels.promote(root, source, 'test')
            for path in pages:
                self.assertEqual(path.read_text(encoding='utf-8'),
                                 'prefix<span data-zm="version">test</span><span data-zm="platforms">Пока только на Linux x64</span>suffix')

    def test_site_templates_cover_all_launcher_targets_and_escape_version(self):
        project = Path(__file__).resolve().parents[1]
        targets = ['macos-aarch64', 'macos-x86_64', 'windows-x86_64', 'linux-x86_64']
        release = dict(version='1<&', entrypoints=dict.fromkeys(targets, 'zero-mandate'))
        for page in ['site', 'zero-mandate', 'updates']:
            text = (project / 'deploy' / page / 'index.html').read_text(encoding='utf-8')
            rendered = channels.render_test_page(text, release)
            self.assertIn('Windows x64 · Linux x64 · Mac с Intel · Mac с Apple Silicon', rendered)
            self.assertNotIn('Пока только на Mac с Intel', rendered)
            if page == 'updates':
                self.assertIn('1&lt;&amp;', rendered)
            self.assertEqual(rendered, channels.render_test_page(rendered, release))

    def test_failed_site_write_restores_test_pointer_and_other_pages(self):
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as folder:
            public = Path(folder)
            root = public / 'updates'
            root.mkdir()
            source = self.release(root)
            pointer = root / 'manifest-test-v1.json'
            pointer.write_bytes(b'previous')
            original = b'<span data-zm="platforms">old</span>'
            home = public / 'index.html'
            home.write_bytes(original)
            news = root / 'index.html'
            news.write_bytes(original)
            replace = channels.replace_file

            def fail_news(path, data):
                if path == news.resolve():
                    raise OSError("No space")
                replace(path, data)

            with patch.object(channels, 'replace_file', fail_news):
                with self.assertRaises(OSError):
                    channels.promote(root, source, 'test', channels.sha(b'previous'))
            self.assertEqual(pointer.read_bytes(), b'previous')
            self.assertEqual(home.read_bytes(), original)
            self.assertEqual(news.read_bytes(), original)
