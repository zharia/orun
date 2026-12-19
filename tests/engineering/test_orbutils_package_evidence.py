from __future__ import annotations

from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/redox/build-orbutils-package.sh"


class OrbutilsPackageEvidenceTests(unittest.TestCase):
    def test_archive_inventory_and_checksums_are_checkout_relative(self):
        source = SCRIPT.read_text(encoding="utf-8")
        self.assertIn('relative_output_dir="${output_dir#"$REDOX_CHECKOUT"/}"', source)
        self.assertIn('find . -type f \\( -name \'*.pkgar\' -o -name \'*.tar.gz\' \\) -print0', source)
        self.assertIn('(cd "$REDOX_CHECKOUT" && sha256sum "$archive")', source)
        self.assertNotIn('find "$output_dir" -type f', source)
        self.assertNotIn('sha256sum "$archive"\n', source)

    def test_evidence_does_not_depend_on_runner_workspace_path(self):
        source = SCRIPT.read_text(encoding="utf-8")
        self.assertIn('printf \'%s/%s\\n\' "$relative_output_dir" "$relative_archive"', source)
        self.assertIn('package-archives.sha256', source)
        self.assertIn('package-archives.list', source)


    def test_package_cache_key_is_stable_and_only_successful_builds_publish(self):
        workflow = (ROOT / ".github/workflows/build-orbutils-package.yml").read_text(encoding="utf-8")
        restore = workflow.split("      - name: Restore compatible Redox build cache", 1)[1].split("      - name:", 1)[0]
        save = workflow.split("      - name: Save reusable Redox build cache", 1)[1].split("      - name:", 1)[0]
        self.assertIn("key: redox-build-v2-", restore)
        self.assertIn("hashFiles(", restore)
        self.assertIn("podman/redox-base-containerfile", restore)
        self.assertNotIn("github.run_id", restore)
        self.assertNotIn("github.run_attempt", restore)
        self.assertIn("steps.cache.outputs.cache-hit != 'true'", save)
        self.assertIn("if: success()", save)
        self.assertIn("key: redox-build-v2-", save)
        self.assertEqual(restore.split("key: ", 1)[1].splitlines()[0], save.split("key: ", 1)[1].splitlines()[0])
        self.assertNotIn("if: always()", save)


if __name__ == "__main__":
    unittest.main()
