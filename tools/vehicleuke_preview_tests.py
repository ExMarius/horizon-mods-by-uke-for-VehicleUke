#!/usr/bin/env python3
"""Tests for VehicleUke's live preview watcher and atomic model publication."""
import contextlib
import io
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from vehicleuke_preview_server import Studio, fingerprint, publish_file


class PreviewTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix='vehicleuke-preview-test-')
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.studio = self.root / 'docs' / 'vehicleuke'
        self.source = self.root / 'native' / 'vehicleuke' / 'src' / 'model.rs'
        self.source.parent.mkdir(parents=True)
        self.source.write_text('initial')
        self.studio.mkdir(parents=True)
        (self.studio / 'model.js').write_text('old model')
        self.watcher = Studio(self.root, self.studio, rustc='mock-rustc')

    def run_generation(self, command, **kwargs):
        if command[0] == 'mock-rustc':
            Path(command[-1]).write_text('binary')
        elif '--json' in command:
            for option in ('--json', '--obj', '--collision', '--mtl'):
                Path(command[command.index(option) + 1]).write_text(option)
        else:
            output = Path(command[command.index('--output') + 1])
            output.mkdir(parents=True)
            (output / 'textures').mkdir()
            (output / 'textures' / 'paint.png').write_bytes(b'paint')
            (output / 'model.js').write_text('new model')
        return subprocess.CompletedProcess(command, 0)

    def test_revision_detects_static_edits(self):
        before = self.watcher.status()['revision']
        (self.studio / 'preview.js').write_text('changed')
        after = self.watcher.status()['revision']
        self.assertNotEqual(before, after)
        self.assertEqual(after, fingerprint(self.studio / name for name in ('index.html', 'style.css', 'preview.js', 'model.js')))

    def test_reference_roof_is_part_of_the_interior_camera(self):
        script = (Path(__file__).resolve().parents[1] / 'docs' / 'vehicleuke' / 'preview.js').read_text(encoding='utf-8')
        interior = script.split('const interiorNames=new Set([', 1)[1].split(']);', 1)[0]
        self.assertIn("'roof_interior'", interior)
        self.assertIn("'dashboard'", interior)
        self.assertNotIn("'body_shell'", interior)
        preset = script.split("if(prepare&&name==='interior'){", 1)[1].split('}else', 1)[0]
        self.assertIn('visible.interior=true', preset)
        self.assertIn('visible.exterior=false', preset)
        self.assertIn('visible.wheels=false', preset)
        self.assertIn('interior:{yaw:-.65,elevation:.15,distance:2.60,target:[.15,.70,.20]}', script)

    def test_identical_publication_keeps_the_previous_file(self):
        source = self.root / 'source'
        source.write_text('same')
        target = self.studio / 'model.js'
        target.write_text('same')
        stamp = target.stat().st_mtime_ns
        publish_file(source, target)
        self.assertEqual(stamp, target.stat().st_mtime_ns)

    def test_success_regenerates_model_and_changes_revision(self):
        before = self.watcher.status()['revision']
        self.source.write_text('changed model source')
        with patch('vehicleuke_preview_server.subprocess.run', side_effect=self.run_generation), contextlib.redirect_stdout(io.StringIO()):
            self.assertTrue(self.watcher.refresh())
            self.assertFalse(self.watcher.refresh())
        self.assertEqual((self.studio / 'model.js').read_text(), 'new model')
        self.assertEqual((self.studio / 'textures' / 'paint.png').read_bytes(), b'paint')
        self.assertNotEqual(before, self.watcher.status()['revision'])
        self.assertFalse(self.watcher.status()['building'])
        self.assertIsNone(self.watcher.status()['error'])
        if os.name != 'nt':
            self.assertEqual((self.studio / 'model.js').stat().st_mode & 0o777, 0o644)

    def test_failed_generation_keeps_last_model_and_retries_after_another_edit(self):
        self.source.write_text('invalid model source')
        with patch('vehicleuke_preview_server.subprocess.run', side_effect=subprocess.CalledProcessError(1, 'rustc', stderr='error: invalid geometry')), contextlib.redirect_stderr(io.StringIO()):
            self.assertFalse(self.watcher.refresh())
            self.assertFalse(self.watcher.refresh())
        self.assertEqual((self.studio / 'model.js').read_text(), 'old model')
        self.assertEqual(self.watcher.status()['error'], 'error: invalid geometry')
        self.assertFalse(self.watcher.status()['building'])
        self.source.write_text('fixed model source again')
        with patch('vehicleuke_preview_server.subprocess.run', side_effect=self.run_generation), contextlib.redirect_stdout(io.StringIO()):
            self.assertTrue(self.watcher.refresh())
        self.assertIsNone(self.watcher.status()['error'])


if __name__ == '__main__':
    unittest.main()
