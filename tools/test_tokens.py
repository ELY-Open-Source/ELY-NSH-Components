import copy
import json
import unittest

import tokens


class TokensTest(unittest.TestCase):
    def setUp(self):
        self.tokens = json.loads(tokens.TOKENS.read_text(encoding="utf-8"))

    def test_outputs_are_fresh(self):
        for path, text in tokens.outputs(tokens.load()).items():
            self.assertEqual(path.read_text(encoding="utf-8"), text, path.name)

    def test_rejects_missing_source(self):
        bad = copy.deepcopy(self.tokens)
        bad["space"]["1"]["source"] = []
        self.assertRaisesRegex(ValueError, "space.1", tokens.validate, bad)

    def test_rejects_image_out_of_range(self):
        bad = copy.deepcopy(self.tokens)
        bad["radius"]["key"]["source"][0]["image"] = 11
        self.assertRaisesRegex(ValueError, "radius.key", tokens.validate, bad)

    def test_rejects_unknown_rule(self):
        bad = copy.deepcopy(self.tokens)
        bad["color"]["vermilion-text"]["rule"] = "R99"
        self.assertRaisesRegex(ValueError, "R99", tokens.validate, bad)

    def test_rejects_unknown_role_color(self):
        bad = copy.deepcopy(self.tokens)
        bad["roles"]["accent"]["dark"] = "teal"
        self.assertRaisesRegex(ValueError, "roles.accent.dark", tokens.validate, bad)

    def test_rejects_low_text_contrast(self):
        bad = copy.deepcopy(self.tokens)
        bad["roles"]["muted-foreground"]["value"] = "gray"
        self.assertRaisesRegex(ValueError, "muted-foreground on background", tokens.validate, bad)

    def test_rejects_low_graphic_contrast_in_dark(self):
        bad = copy.deepcopy(self.tokens)
        bad["roles"]["border"]["dark"] = "graphite"
        self.assertRaisesRegex(ValueError, r"border on background \(dark\)", tokens.validate, bad)

    def test_base_cssvars_set_every_role(self):
        css = json.loads(tokens.cssvars(self.tokens))["cssVars"]
        for mode in ("light", "dark"):
            self.assertEqual(set(css[mode]), set(self.tokens["roles"]), mode)

    def test_every_role_has_a_function(self):
        rust = tokens.rust(self.tokens)
        for role in self.tokens["roles"]:
            self.assertIn(f'role("{role}")', rust)


if __name__ == "__main__":
    unittest.main()
