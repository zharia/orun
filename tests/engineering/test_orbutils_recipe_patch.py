from __future__ import annotations

import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PATCHER = ROOT / "scripts/redox/patch-orbutils-recipe.py"


class OrbutilsRecipePatchTests(unittest.TestCase):
    def test_pins_source_and_injects_theme_after_dynamic_init_idempotently(self):
        spec = importlib.util.spec_from_file_location("patch_orbutils_recipe", PATCHER)
        module = importlib.util.module_from_spec(spec)
        assert spec and spec.loader
        spec.loader.exec_module(module)
        recipe = (
            '[package]\ndescription = "Orbital utilities"\n\n'
            '[source]\ngit = "https://gitlab.redox-os.org/redox-os/orbutils.git"\n\n'
            '[build]\ntemplate = "custom"\nscript = """\n'
            'DYNAMIC_INIT\nmkdir -pv "${COOKBOOK_STAGE}/usr/share/ui"\n'
            'COOKBOOK_CARGO_PATH="orbutils" cookbook_cargo\n"""\n'
        )
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "recipe.toml"
            path.write_text(recipe, encoding="utf-8")
            module.patch_recipe(path)
            first = path.read_text(encoding="utf-8")
            self.assertIn(f'rev = "{module.ORBUTILS_REVISION}"', first)
            self.assertLess(first.index("DYNAMIC_INIT"), first.index(module.MARKER))
            self.assertLess(first.index(module.MARKER), first.index('mkdir -pv'))
            self.assertIn("launcher/src/theme.rs", first)
            self.assertIn("background.png", first)
            module.patch_recipe(path)
            self.assertEqual(path.read_text(encoding="utf-8"), first)


if __name__ == "__main__":
    unittest.main()
