from pathlib import Path
import unittest


WORKFLOWS = Path(__file__).resolve().parents[2] / ".github/workflows"


class FocusedWorkflowTests(unittest.TestCase):
    def test_caller_passes_every_dispatch_input_and_keeps_the_scope(self):
        caller = (WORKFLOWS / "release-preflight.yml").read_text(encoding="utf-8")
        child = (WORKFLOWS / "release-focused-test.yml").read_text(encoding="utf-8")
        self.assertIn("uses: ./.github/workflows/release-focused-test.yml", caller)
        self.assertIn("inputs.verify_platform != 'full'", caller)
        self.assertIn("workflow_call:", child)
        for name in ("verify_platform", "verify_package", "verify_filter", "verify_target",
                     "verify_install_only"):
            self.assertIn(f"{name}: ${{{{ inputs.{name} }}}}", caller)
            self.assertIn(f"      {name}:\n", child)
        self.assertIn("No tests matched the requested filter.", child)
        self.assertIn("xvfb-run -a", child)

    def test_independent_reference_requires_an_explicit_focused_dispatch(self):
        caller = (WORKFLOWS / "release-preflight.yml").read_text(encoding="utf-8")
        child = (WORKFLOWS / "release-focused-test.yml").read_text(encoding="utf-8")
        self.assertIn("github.event_name == 'workflow_dispatch' && inputs.verify_platform != 'full'", caller)
        self.assertIn("if: inputs.verify_package == 'katana-export-reference'", child)
        self.assertIn("if: inputs.verify_package != 'katana-export-reference'", child)
        self.assertIn("runner: [ubuntu-24.04, ubuntu-24.04-arm]", child)
        self.assertIn("scripts/feasibility/produce_katana_export_reference.py", child)
        self.assertIn('git diff --exit-code --name-only HEAD -- . ":(exclude)$reference"', child)


if __name__ == "__main__":
    unittest.main()
