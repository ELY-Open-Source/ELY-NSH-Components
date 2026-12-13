import json
import unittest

import gate
import manifest
import source

CATALOG = [
    {"number": "0001", "name": "Button", "zh": "按钮", "domain": "通用", "subcategory": "按钮类"},
    {"number": "0002", "name": "IconButton", "zh": "图标按钮", "domain": "通用", "subcategory": "按钮类"},
    {"number": "0003", "name": "UnbuiltSample", "zh": "未实现样例", "domain": "通用", "subcategory": "文本输入"},
    {"number": "0395", "name": "TradingHotkeyBar", "zh": "交易快捷键栏", "domain": "金融交易", "subcategory": "交易下单"},
]

BUTTON = '''//! 0001 Button: a press target.
pub enum ButtonVariant {
    /// Outline.
    #[default]
    Outline,
    /// Alias 0002 IconButton: a glyph only.
    #[allow(dead_code)]
    IconOnly,
}
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    nsh_base::button()
}
'''

BAR = '''//! 0395 TradingHotkeyBar: buttons in a row.
#[component]
pub fn TradingHotkeyBar(props: TradingHotkeyBarProps) -> impl IntoElement {
    h_stack().child(button())
}
'''


def found(button=BUTTON):
    return [source.parse(source.CRATES / "ely-base/src/styled/button.rs", button),
            source.parse(source.CRATES / "ely-finance/src/trading_hotkey_bar.rs", BAR)]


class ManifestTest(unittest.TestCase):
    def test_outputs_are_fresh(self):
        self.assertEqual(manifest.stale(manifest.outputs()), [])

    def test_records(self):
        records = {r["number"]: r for r in manifest.manifest(CATALOG, found())}
        self.assertEqual(len(records), 4)
        self.assertEqual(records["0001"]["source"], "crates/ely-base/src/styled/button.rs")
        self.assertEqual(records["0001"]["demo"], "gallery/demos/Button.tsx")
        self.assertEqual(records["0001"]["test"], "crates/ely-ui/tests/ui/button.rs")
        self.assertEqual(records["0002"]["aliasOf"], {"number": "0001", "name": "Button", "variant": "iconOnly"})
        self.assertEqual(records["0002"]["demo"], records["0001"]["demo"])
        self.assertEqual(records["0003"]["source"], None)
        self.assertEqual(records["0395"]["dependencies"], ["0001"])

    def test_alias_must_be_in_the_catalog(self):
        bad = BUTTON.replace("Alias 0002 IconButton", "Alias 0002 IconBtn")
        self.assertRaisesRegex(ValueError, "not in the catalog", manifest.aliases, found(bad), CATALOG)

    def test_alias_of_a_component_fails(self):
        bad = BUTTON.replace("Alias 0002 IconButton", "Alias 0395 TradingHotkeyBar")
        self.assertRaisesRegex(ValueError, "already", manifest.aliases, found(bad), CATALOG)

    def test_alias_outside_its_own_variant_enum_fails(self):
        bad = BUTTON.replace("pub enum ButtonVariant {", "pub enum Other {")
        self.assertRaisesRegex(ValueError, "members of ButtonVariant", manifest.aliases, found(bad), CATALOG)

    def test_source_must_match_the_catalog(self):
        wrong = BUTTON.replace("//! 0001 Button:", "//! 0003 Button:").replace("Alias 0002", "Alias 0099")
        self.assertRaisesRegex(ValueError, "0003 Button，清单为 UnbuiltSample", manifest.manifest, CATALOG, found(wrong))
        twice = found() + [source.parse(source.CRATES / "ely-base/src/styled/other.rs", BUTTON)]
        self.assertTrue(any("重复" in f for f in manifest.check_catalog(twice, CATALOG)))

    def test_alias_modules(self):
        modules = manifest.alias_modules(manifest.manifest(CATALOG, found()))
        text = modules[manifest.ROOT / "ely" / "aliases.tsx"]
        self.assertIn('import { Button, type ButtonProps } from "ely/ui";', text)
        self.assertIn('export const IconButton = (props: Omit<ButtonProps, "variant">) => <Button {...props} '
                      'variant="iconOnly" />;', text)
        self.assertEqual(manifest.alias_modules(manifest.manifest(CATALOG, found(BUTTON.replace("Alias", "A")))), {})

    def test_pages_list_aliases_with_their_main_demo(self):
        text = manifest.pages(manifest.manifest(CATALOG, found()), CATALOG)
        self.assertIn('{ number: "0002", name: "IconButton", domain: "general", group: 1, load: () => import("./demos/Button") },', text)
        self.assertNotIn("UnbuiltSample", text)

    def test_groups_count_subcategories_within_their_domain(self):
        self.assertEqual(manifest.groups(CATALOG), {"0001": 1, "0002": 1, "0003": 2, "0395": 1})

    def test_every_catalog_domain_has_a_key(self):
        catalog = json.loads(source.CATALOG.read_text(encoding="utf-8"))
        self.assertEqual(list(dict.fromkeys(e["domain"] for e in catalog)), list(manifest.DOMAINS))
        self.assertEqual(len(set(manifest.DOMAINS.values())), 22)

    def test_gate_batch_coverage(self):
        records = manifest.manifest(CATALOG, found())
        self.assertEqual(gate.check_batch({1, 2}, records), [])
        self.assertEqual(gate.check_batch({3}, records), ["0003 UnbuiltSample 缺 source、demo、test、perf"])


if __name__ == "__main__":
    unittest.main()
