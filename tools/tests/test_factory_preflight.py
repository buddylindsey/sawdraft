"""Read-only preflight catches common build blockers without provisioning anything."""
import contextlib
import importlib.util
import io
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('factory_preflight',
    Path(__file__).resolve().parents[1] / 'factory/preflight.py')
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)


class PreflightTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.cache = self.root / 'new/cache'
        self.output = io.StringIO()
        self.addCleanup(patch.stopall)
        patch.dict(os.environ, CARGO_TARGET_DIR=str(self.cache), CARGO_BUILD_JOBS='3').start()
        patch.object(p.Path, 'cwd', return_value=self.root).start()
        self.version = patch.object(p.subprocess, 'run', return_value=SimpleNamespace(returncode=0, stdout='component version')).start()
        self.which = patch.object(p.shutil, 'which', return_value='/usr/bin/tool').start()
        self.disk = patch.object(p.shutil, 'disk_usage', return_value=SimpleNamespace(free=12 * 1024 ** 3)).start()

    def probe(self, native=False):
        with contextlib.redirect_stdout(self.output):
            result = p.check_environment(native)
        self.assertFalse(self.cache.exists(), 'preflight must not create the cache')
        return result

    def test_basic_check_reports_configured_cache_without_requiring_native_tools(self):
        with patch.object(p.ctypes, 'CDLL', side_effect=AssertionError('no native probe')):
            self.assertEqual(self.probe(), 0)
        self.assertEqual([c.args[0] for c in self.which.call_args_list], ['git', 'cargo', 'make'])
        self.assertIn(str(self.cache), self.output.getvalue())
        self.assertIn('CARGO_BUILD_JOBS=3', self.output.getvalue())
        self.assertTrue(all(c.args[0] == self.root for c in self.disk.call_args_list))

    def test_missing_tool_and_low_disk_fail_with_actionable_messages(self):
        self.which.side_effect = lambda cmd: None if cmd == 'cargo' else '/bin/tool'
        self.disk.return_value = SimpleNamespace(free=1024 ** 3)
        self.assertEqual(self.probe(), 1)
        self.assertIn('Missing command: cargo', self.output.getvalue())
        self.version.assert_not_called()
        self.assertIn('Less than 2 GiB', self.output.getvalue())

    def test_marginal_space_warns_without_stopping(self):
        self.disk.return_value = SimpleNamespace(free=5 * 1024 ** 3)
        self.assertEqual(self.probe(), 0)
        self.assertIn('Warning:', self.output.getvalue())

    def test_rustfmt_and_clippy_are_probed_through_the_active_cargo(self):
        self.assertEqual(self.probe(), 0)
        self.assertEqual([call.args[0] for call in self.version.call_args_list],
                         [['cargo', 'fmt', '--version'], ['cargo', 'clippy', '--version']])
        self.assertTrue(all(call.kwargs['timeout'] == 10 for call in self.version.call_args_list))

    def test_missing_or_broken_components_fail_preflight(self):
        for component in ('fmt', 'clippy'):
            with self.subTest(component=component):
                self.version.side_effect = lambda cmd, **kw: SimpleNamespace(
                    returncode=1 if cmd[1] == component else 0, stdout='component unavailable')
                self.assertEqual(self.probe(), 1)
                self.assertIn(f'cargo {component} --version failed', self.output.getvalue())
        for error in (FileNotFoundError('cargo disappeared'), p.subprocess.TimeoutExpired('cargo', 10)):
            with self.subTest(error=error):
                self.version.side_effect = error
                self.assertEqual(self.probe(), 1)
                self.assertIn('could not run', self.output.getvalue())

    def test_optional_native_probe_catches_missing_runtime_library(self):
        with patch.object(p.sys, 'platform', 'linux'), patch.object(p.ctypes, 'CDLL', side_effect=OSError('missing')):
            self.assertEqual(self.probe(native=True), 1)
        self.assertIn('libxkbcommon-x11.so.0', self.output.getvalue())
        self.assertIn('xwininfo', [c.args[0] for c in self.which.call_args_list])
        self.assertIn('not desktop interaction or container permissions', self.output.getvalue())


if __name__ == '__main__':
    unittest.main()
