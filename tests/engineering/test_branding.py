from __future__ import annotations

import importlib.util
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/redox/branding.py"
SPEC = importlib.util.spec_from_file_location("orun_branding", SCRIPT)
branding = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(branding)


class BrandingManifestTests(unittest.TestCase):
    def test_approved_tokens_and_layer_graph_validate(self):
        brand, manifest = branding.validate()
        self.assertEqual(brand["display_name"], "Ọ̀run")
        self.assertEqual(set(manifest["layers"]), {"L1", "L2", "L3"})

    def test_fingerprints_are_stable_and_layer_specific(self):
        _, manifest = branding.validate()
        graph = manifest["layers"]
        first = branding.fingerprint("L2", graph)
        second = branding.fingerprint("L2", graph)
        self.assertEqual(first, second)
        self.assertEqual(len(first), 64)
        self.assertNotEqual(first, branding.fingerprint("L1", graph))

    def test_dependency_cycle_is_rejected(self):
        graph = {
            "L1": {"dependencies": ["L2"]},
            "L2": {"dependencies": ["L1"]},
        }
        with self.assertRaisesRegex(ValueError, "cycle"):
            branding._check_acyclic(graph)

    def test_candidate_workflow_stages_l1_and_l2_outside_checkout(self):
        workflow = (ROOT / ".github/workflows/compose-branding-candidate.yml").read_text()
        self.assertIn('branding_stage="$RUNNER_TEMP/orun-branding"', workflow)
        self.assertIn('--output "$branding_stage/l1"', workflow)
        self.assertIn('--output "$branding_stage/l2"', workflow)
        self.assertIn('--overlay-root "$BRANDING_OVERLAY_ROOT"', workflow)
        self.assertNotIn('--output .candidate/l1', workflow)
        self.assertNotIn('--output .candidate/l2', workflow)
        self.assertNotIn('--overlay-root .candidate/l2', workflow)

    def test_cli_is_host_only_and_does_not_need_redox_tools(self):
        result = subprocess.run(
            [sys.executable, str(SCRIPT), "validate"],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
        )
        self.assertIn("valid", result.stdout.lower())


if __name__ == "__main__":
    unittest.main()
