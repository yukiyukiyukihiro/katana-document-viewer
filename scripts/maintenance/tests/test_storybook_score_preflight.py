import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[3]
RUNNER = ROOT / "scripts/maintenance/reference_score.py"


class StorybookScorePreflightTest(unittest.TestCase):
    def test_isolates_both_caches_and_cleans_up_after_success_or_failure(self):
        probe = """import os, sys
from pathlib import Path
root = Path(os.environ["TMPDIR"])
diagrams = Path(os.environ["KDV_DIAGRAM_CACHE_DIR"])
assert diagrams.parent == root
diagrams.mkdir()
(root / "katana_mermaid_cache").mkdir()
Path(sys.argv[1]).write_text(str(root))
sys.exit(int(sys.argv[2]))
"""
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory).resolve()
            record = base / "record"
            env = dict(os.environ, TMPDIR=str(base), KDV_DIAGRAM_CACHE_DIR=str(base))
            for status in (0, 17):
                result = subprocess.run(
                    [sys.executable, str(RUNNER), sys.executable, "-c", probe, str(record), str(status)],
                    env=env, check=False,
                )
                self.assertEqual(result.returncode, status)
                temporary = Path(record.read_text())
                self.assertEqual(temporary.parent, base)
                self.assertFalse(temporary.exists())
                record.unlink()

    def test_score_check_groups_reference_cases_in_one_isolated_run(self):
        dry = subprocess.run(
            ["just", "--dry-run", "storybook-score-check"], cwd=ROOT,
            capture_output=True, text=True, check=True,
        )
        commands = (dry.stdout + dry.stderr).replace("\\\n", " ").splitlines()
        grouped = [line for line in commands if "scripts/maintenance/reference_score.py" in line]
        self.assertEqual(len(grouped), 1)
        self.assertEqual(grouped[0].count("storybook_score_visual_uses_katana_"), 3)
        self.assertIn("storybook_sample_top_local_text_metrics_match_katana_reference", grouped[0])
        self.assertIn("storybook_sample_diagrams_local_svg_metrics_match_katana_reference", grouped[0])
        self.assertIn("linux_origins::", grouped[0])

    def test_arm64_diagnoses_missing_and_conflicting_fonts(self):
        check = runpy.run_path(str(RUNNER))["check_arm64_fonts"]
        with tempfile.TemporaryDirectory() as directory:
            fonts = Path(directory)
            alternative = fonts / "truetype/liberation2/LiberationSans-Regular.ttf"
            alternative.parent.mkdir(parents=True)
            alternative.touch()
            with self.assertRaises(SystemExit) as rejection:
                check(fonts)
            self.assertIn("NotoSansCJK-Regular.ttc", str(rejection.exception))
            self.assertIn(str(alternative), str(rejection.exception))

    def test_preflight_is_the_formal_acceptance_score_command(self):
        env = os.environ.copy()
        env.pop("RUSTFLAGS", None)
        def just(*args):
            return subprocess.run(["just", *args], cwd=ROOT, env=env, capture_output=True, text=True, check=True)
        acceptance = just("--dry-run", "storybook-acceptance-artifact")
        self.assertIn("just storybook-reference-score-artifact", acceptance.stdout + acceptance.stderr)
        preflight = just("--dry-run", "storybook-reference-score-artifact")
        command = preflight.stdout + preflight.stderr
        self.assertIn("python3 scripts/maintenance/reference_score.py", command)
        self.assertIn("KDV_STORYBOOK_PREVIEW_CROP_DUMP_DIR=", command)
        self.assertIn("storybook_score_visual_uses_katana_", command)
        self.assertEqual(just("--evaluate", "RUSTFLAGS").stdout.strip(), "-D warnings")


if __name__ == "__main__":
    unittest.main()
