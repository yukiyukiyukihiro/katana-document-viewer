"""失敗した試行と再実行の出力を混同しないための回帰テスト。"""

import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from scripts.release.collect_sidebar_diagnostics import append_record, output_record


class SidebarAttemptEvidence(unittest.TestCase):
    def test_failed_attempt_preserves_exit_status_and_only_fresh_files(self):
        with TemporaryDirectory() as root:
            directory = Path(root)
            log = directory / "diagnostics.json"
            targets = [directory / f"{stage}.png" for stage in ("hover", "click", "settings")]
            targets[1].write_bytes(b"old")
            append_record(log, {"phase": "preflight", "exit_status": 0,
                                "outputs": [output_record(path) for path in targets]})
            targets[0].write_bytes(b"current")
            append_record(log, {"phase": "exit", "exit_status": 23,
                                "outputs": [output_record(path) for path in targets]})
            event = json.loads(log.read_text())["events"][-1]
            self.assertEqual(event["exit_status"], 23)
            self.assertEqual(event["missing_or_stale_outputs"],
                             [str(path.resolve()) for path in targets[1:]])
            self.assertEqual(event["outputs"][0]["parent"]["inode"], directory.stat().st_ino)
            self.assertEqual(event["outputs"][0]["parent"]["device"], directory.stat().st_dev)

    def test_missing_target_in_exit_list_cannot_be_accepted(self):
        with TemporaryDirectory() as root:
            log = Path(root) / "diagnostics.json"
            target = Path(root) / "click.png"
            append_record(log, {"phase": "preflight", "exit_status": 0,
                                "outputs": [output_record(target)]})
            with self.assertRaisesRegex(ValueError, "click.png"):
                append_record(log, {"phase": "exit", "exit_status": 0, "outputs": []})

    def test_dangling_link_keeps_requested_and_resolved_paths(self):
        with TemporaryDirectory() as root:
            directory = Path(root)
            link = directory / "click.png"
            target = directory / "missing" / "click.png"
            link.symlink_to(target)
            event = output_record(link)
            self.assertEqual(event["requested_path"], str(link.absolute()))
            self.assertEqual(event["path"], str(target.resolve()))
            self.assertFalse(event["parent"]["exists"])


class SidebarPublication(unittest.TestCase):
    def test_only_complete_new_frames_can_replace_previous_capture(self):
        from scripts.release.capture_sidebar_frames import frames, publish

        png = (Path(__file__).resolve().parents[2]
               / "assets/reference/katana/preview_crops/sample-top-linux-aarch64.png").read_bytes()
        with TemporaryDirectory() as directory:
            root = Path(directory)
            output = root / "sidebar.png"
            attempt = root / "attempt" / output.name
            attempt.parent.mkdir()
            previous = frames(output)
            for path in previous:
                path.write_bytes(png)
            identities = [path.stat().st_ino for path in previous]
            current = frames(attempt)
            hover = current[0]
            for path in current[1:]:
                path.write_bytes(png)

            with self.assertRaisesRegex(ValueError, "missing new sidebar image"):
                publish(attempt, output)
            hover.write_bytes(png[:-12])
            with self.assertRaisesRegex(ValueError, "incomplete sidebar PNG"):
                publish(attempt, output)
            self.assertEqual([path.stat().st_ino for path in previous], identities)
            hover.write_bytes(png)
            captured = [path.stat().st_ino for path in current]
            publish(attempt, output)
            self.assertEqual([path.stat().st_ino for path in previous], captured)
            self.assertFalse(list(attempt.parent.iterdir()))

    def test_output_link_is_rejected_before_any_frame_is_replaced(self):
        from scripts.release.capture_sidebar_frames import frames, publish

        source = (Path(__file__).resolve().parents[2]
                  / "assets/reference/katana/preview_crops/sample-top-linux-aarch64.png")
        with TemporaryDirectory() as directory:
            root = Path(directory)
            output = root / "sidebar.png"
            output.symlink_to(root / "not-an-output")
            attempt = root / "fresh.png"
            for path in frames(attempt):
                path.write_bytes(source.read_bytes())
            with self.assertRaisesRegex(ValueError, "invalid sidebar destination"):
                publish(attempt, output)
            self.assertTrue(output.is_symlink())
            self.assertTrue(all(path.is_file() for path in frames(attempt)))
