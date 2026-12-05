import unittest

import manifest


class ManifestTest(unittest.TestCase):
    def test_list_has_every_entry_once_with_its_domain(self):
        listed = manifest.read_list()
        self.assertEqual(len(listed), manifest.TOTAL)
        self.assertEqual(len({entry.name for entry in listed}), manifest.TOTAL)
        self.assertEqual((listed[0].id, listed[0].name, listed[0].domain), ("0001", "Button", "通用"))
        self.assertEqual(listed[300].domain, "硬件控件")
        self.assertEqual(listed[-1].id, "2640")

    def test_snake_matches_the_component_builders(self):
        self.assertEqual(manifest.snake("Knob"), "knob")
        self.assertEqual(manifest.snake("XYPad"), "xy_pad")
        self.assertEqual(manifest.snake("FloatingActionButton"), "floating_action_button")
        self.assertEqual(manifest.snake("Heatmap"), "heatmap")

    def test_only_code_counts(self):
        source = manifest.strip_code('// base::knob()\nlet s = "base::fader()"; base::button()')
        self.assertEqual(manifest.BASE_CALL.findall(source), ["button"])
        self.assertEqual(manifest.BASE_CALL.findall("nsh_base::data_table()"), [])

    def test_literals_and_nested_comments_hide_nothing_and_add_nothing(self):
        calls = lambda source: manifest.BASE_CALL.findall(manifest.strip_code(source))
        self.assertEqual(calls('let u = "https://example.com"; base::button(); let s = "x";'), ["button"])
        self.assertEqual(calls("/* outer /* inner */ base::knob() */ base::button()"), ["button"])
        self.assertEqual(calls('r#"base::knob() "quoted""#; base::button()'), ["button"])
        self.assertEqual(calls("let c = '}'; let q = '\\''; base::button()"), ["button"])
        body = manifest.body_at(manifest.strip_code("fn a() { let c = '}'; base::button() }"), 0)
        self.assertIn("base::button()", body)
        self.assertEqual(calls("fn f<'a>(x: &'a str) { base::button() }"), ["button"])

    def test_components_with_attribute_docs_are_found(self):
        source = manifest.strip_code('#[component]\n#[doc = "A knob."]\npub fn Knob(props: KnobProps) {}')
        self.assertEqual(manifest.COMPONENT.findall(source), ["Knob"])

    def test_an_out_of_line_test_module_erases_nothing(self):
        source = manifest.strip_code(
            "#[cfg(test)]\nmod tests;\n#[component]\npub fn Button() -> impl IntoElement { base::box_() }"
        )
        self.assertEqual(manifest.COMPONENT.findall(manifest.without_tests(source)), ["Button"])
        inline = manifest.without_tests("pub fn A() {}\n#[cfg(test)]\nmod tests { fn t() {} }\npub fn B() {}")
        self.assertNotIn("fn t", inline)
        self.assertIn("pub fn B", inline)

    def test_body_is_brace_matched(self):
        source = "fn a() { if x { y } } fn b() { z }"
        self.assertEqual(manifest.body_at(source, 0), "{ if x { y } }")


if __name__ == "__main__":
    unittest.main()
