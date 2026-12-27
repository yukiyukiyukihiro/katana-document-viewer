import contextlib
import io
import json
from pathlib import Path
import runpy
import sys
import unittest


VERIFIER = runpy.run_path(str(Path(__file__).with_name("verify-registry-consumer-link.py")))


class RegistryConsumerProcessTests(unittest.TestCase):
    def invoke(self, stdout: str, stderr: str, code: int = 0):
        producer = (
            "import sys\n"
            f"print({stderr!r}, file=sys.stderr, flush=True)\n"
            f"print({stdout!r}, flush=True)\n"
            f"sys.exit({code})"
        )
        return VERIFIER["run"]([sys.executable, "-c", producer], cwd=Path.cwd(), environment={})

    def test_metadata_keeps_progress_out_of_json(self):
        result = self.invoke('{"packages": []}', "[cargo] downloading")
        diagnostics = io.StringIO()
        with contextlib.redirect_stderr(diagnostics):
            self.assertEqual(VERIFIER["metadata_document"](result), {"packages": []})
        self.assertEqual(diagnostics.getvalue().strip(), "[cargo] downloading")

    def test_invalid_stdout_fails_even_with_json_on_stderr(self):
        result = self.invoke("invalid", "{}")
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(json.JSONDecodeError):
            VERIFIER["metadata_document"](result)

    def test_failed_command_reports_both_streams(self):
        with self.assertRaises(RuntimeError) as failure:
            self.invoke("partial", "failed to download", 7)
        diagnostic = str(failure.exception).split("failed (7):", 1)
        self.assertEqual(len(diagnostic), 2)
        self.assertIn("partial", diagnostic[1])
        self.assertIn("failed to download", diagnostic[1])

    def test_conversion_markers_are_counted_across_both_streams(self):
        marker = "stage=office.conversion ok"
        for stdout, stderr in [(marker, ""), ("", marker)]:
            result = self.invoke(stdout, stderr)
            self.assertEqual(VERIFIER["conversion_errors"](result, "cold"), [])
            self.assertTrue(VERIFIER["conversion_errors"](result, "restart"))
        self.assertTrue(VERIFIER["conversion_errors"](self.invoke(marker, marker), "cold"))
        self.assertEqual(VERIFIER["conversion_errors"](self.invoke("", ""), "restart"), [])
