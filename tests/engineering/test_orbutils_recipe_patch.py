from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PATCHER = ROOT / "scripts/redox/patch-orbutils-recipe.py"


def load_patcher():
    spec = importlib.util.spec_from_file_location("patch_orbutils_recipe", PATCHER)
    module = importlib.util.module_from_spec(spec)
    assert spec and spec.loader
    spec.loader.exec_module(module)
    return module


def fixture_recipe():
    # Cookbook recipes use TOML multiline basic strings. Shell variables are
    # literal; TOML does not permit a backslash before '$'.
    return "\n".join([
        '[package]',
        'description = "Orbital utilities"',
        '',
        '[source]',
        'git = "https://gitlab.redox-os.org/redox-os/orbutils.git"',
        '',
        '[build]',
        'template = "custom"',
        'script = """',
        'DYNAMIC_INIT',
        'mkdir -pv "${COOKBOOK_STAGE}/usr/share/ui"',
        'COOKBOOK_CARGO_PATH="orbutils" cookbook_cargo',
        'COOKBOOK_CARGO_PATH="launcher" cookbook_cargo',
        '"""',
        '',
    ])


class OrbutilsRecipePatchTests(unittest.TestCase):
    def test_pins_source_and_injects_theme_after_dynamic_init_idempotently(self):
        module = load_patcher()
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "recipe.toml"
            path.write_text(fixture_recipe(), encoding="utf-8")
            module.patch_recipe(path)
            first = path.read_text(encoding="utf-8")
            self.assertIn(f'rev = "{module.ORBUTILS_REVISION}"', first)
            self.assertLess(first.index("DYNAMIC_INIT"), first.index(module.MARKER))
            self.assertLess(first.index(module.MARKER), first.index("mkdir -pv"))
            self.assertIn("launcher/src/theme.rs", first)
            self.assertIn("background.png", first)
            parsed = tomllib.loads(first)
            self.assertEqual(parsed["source"]["rev"], module.ORBUTILS_REVISION)
            module.patch_recipe(path)
            self.assertEqual(path.read_text(encoding="utf-8"), first)

    def test_embedded_source_patch_modifies_exact_pinned_source_context(self):
        module = load_patcher()
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            recipe_path = base / "recipe.toml"
            recipe_path.write_text(fixture_recipe(), encoding="utf-8")
            module.patch_recipe(recipe_path)
            parsed = tomllib.loads(recipe_path.read_text(encoding="utf-8"))
            self.assertEqual(parsed["source"]["rev"], module.ORBUTILS_REVISION)
            build_script = parsed["build"]["script"]
            delimiter = 'python3 - "$COOKBOOK_SOURCE" <<\'PY\'\n'
            start = build_script.index(delimiter) + len(delimiter)
            end = build_script.index("\nPY\n", start)
            patch_script = build_script[start:end]
            source = base / "source"
            files = {
                "launcher/src/theme.rs": "Color::rgba(0x1B, 0x1B, 0x1B, 224)\nColor::rgba(0x36, 0x36, 0x36, 224)\nColor::rgb(0xE7, 0xE7, 0xE7)\n",
                "orbutils/src/orblogin/main.rs": "Color::rgb(39, 72, 105)\nColor::rgb(59, 102, 135)\nColor::rgb(29, 29, 29)\n",
                "orbutils/src/background/main.rs": '    "/usr/share/ui/background.jpg".to_string()\n',
            }
            for rel, content in files.items():
                path = source / rel
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content, encoding="utf-8")
            result = subprocess.run(
                [sys.executable, "-", str(source)],
                input=patch_script,
                text=True,
                capture_output=True,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            launcher = (source / "launcher/src/theme.rs").read_text()
            login = (source / "orbutils/src/orblogin/main.rs").read_text()
            background = (source / "orbutils/src/background/main.rs").read_text()
            self.assertIn("0x02, 0x0A, 0x13", launcher)
            self.assertIn("0x08, 0x43, 0x86", launcher)
            self.assertIn("0xFF, 0xFF, 0xFF", launcher)
            self.assertIn("Color::rgb(8, 67, 134)", login)
            self.assertIn("Color::rgb(100, 166, 247)", login)
            self.assertIn("Color::rgb(2, 10, 19)", login)
            self.assertIn("/usr/share/ui/background.png", background)
            self.assertIn("/usr/share/ui/background.jpg", background)
            self.assertIn('for name in &["/usr/share/ui/background.png", "/usr/share/ui/background.jpg"] {\n        if std::path::Path::new(name).is_file() {\n            return (*name).to_string();\n        }\n    }\n', background)
            self.assertNotIn(r"\n", background)
            before = {rel: (source / rel).read_bytes() for rel in files}
            repeated = subprocess.run(
                [sys.executable, "-", str(source)],
                input=patch_script,
                text=True,
                capture_output=True,
            )
            self.assertEqual(repeated.returncode, 0, repeated.stderr)
            self.assertEqual(before, {rel: (source / rel).read_bytes() for rel in files})


if __name__ == "__main__":
    unittest.main()
