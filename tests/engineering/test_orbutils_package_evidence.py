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


if __name__ == "__main__":
    unittest.main()
