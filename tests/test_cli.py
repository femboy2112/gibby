import os
import subprocess
import sys
import unittest
from unittest.mock import patch

from gibby.cli import shell_argv


class CliTests(unittest.TestCase):
    def test_help_headless(self):
        p = subprocess.run([sys.executable, "-m", "gibby", "--help"],
                           capture_output=True, text=True, timeout=5)
        self.assertEqual(p.returncode, 0)
        self.assertIn("--smoke", p.stdout)

    def test_version_headless(self):
        p = subprocess.run([sys.executable, "-m", "gibby", "--version"],
                           capture_output=True, text=True, timeout=5)
        self.assertEqual(p.returncode, 0)
        self.assertEqual(p.stdout.strip(), "0.0.0")

    def test_absolute_shell(self):
        with patch.dict(os.environ, {"SHELL": "/bin/sh"}):
            self.assertEqual(shell_argv(), ["/bin/sh"])

    def test_invalid_shell(self):
        with patch.dict(os.environ, {"SHELL": "sh"}):
            with self.assertRaises(ValueError):
                shell_argv()
