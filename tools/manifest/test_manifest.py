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

    def test_deps_come_from_base_constructors_and_types(self):
        base = ["Knob", "Fader", "Button"]
        self.assertEqual(manifest.deps_of(["knob", "FaderProps", "Button", "ButtonVariant"], [], base, "Panel"),
                         ["Button", "Fader", "Knob"])
        with self.assertRaises(SystemExit):
            manifest.deps_of(["painter"], [], base, "Panel")

    def test_style_imports_count_only_from_the_components_own_module(self):
        base = ["IconButton", "Label"]
        style = ["icon_button::icon_button", "typography::label", "adapt::touch_target"]
        self.assertEqual(manifest.deps_of([], style, base, "TextField"), ["IconButton"])

    def test_scan_finds_the_crate_components(self):
        found = manifest.components([entry.name for entry in manifest.read_list()[:360]])
        self.assertLessEqual({"Button", "DataTable", "Dialog", "Fader", "Knob", "Oscilloscope"}, set(found))
        self.assertEqual(found["Knob"].path.name, "knob.rs")

    def test_a_component_built_by_its_neighbour_in_one_file_is_a_dependency(self):
        found = manifest.components([entry.name for entry in manifest.read_list()[:360]])
        self.assertEqual(found["KpiStrip"].deps, ["StatCard"])
        self.assertEqual(found["StatCard"].deps, [])
        self.assertNotIn("Stepper", found["NumberField"].deps)

if __name__ == "__main__":
    unittest.main()
