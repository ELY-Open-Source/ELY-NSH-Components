import tempfile
import unittest
from pathlib import Path

import compose

TOML = '[[component]]\nnumber = "0361"\nname = "QuoteHeader"\n'


class Fingerprint(unittest.TestCase):
    def test_line_endings_do_not_change_it(self):
        with tempfile.TemporaryDirectory(dir=compose.ROOT) as root:
            lf, crlf = Path(root, "lf"), Path(root, "crlf")
            for folder, ending in ((lf, b"\n"), (crlf, b"\r\n")):
                folder.mkdir()
                (folder / "a.toml").write_bytes(TOML.encode().replace(b"\n", ending))
            self.assertEqual(compose.fingerprint(lf), compose.fingerprint(crlf))

    def test_it_is_the_hash_of_the_text_git_stores(self):
        with tempfile.TemporaryDirectory(dir=compose.ROOT) as root:
            (Path(root) / "a.toml").write_bytes(TOML.encode().replace(b"\n", b"\r\n"))
            self.assertEqual(compose.fingerprint(Path(root)), compose.hashlib.sha256(TOML.encode()).hexdigest()[:8])


class CopyTransform(unittest.TestCase):
    def test_override_value_preserves_segments_and_placeholders(self):
        self.assertEqual(compose.override_value("One | {n} of {total}", 3), "QV3S0 | QV3S1 {n} {total}")

    def test_unknown_copy_key_fails(self):
        with self.assertRaisesRegex(ValueError, "unknown copy key"):
            compose.transform_copy("button().label(copy::MISSING)", {"KNOWN"}, "Test")

    def test_unclassified_static_str_helper_fails(self):
        with self.assertRaisesRegex(ValueError, "unclassified &'static str"):
            compose.transform_copy("let f = |x: &'static str| x; button().label(f(copy::A))", {"A"}, "Test")

    def test_validate_copy_all_domains_overridable(self):
        total, failures = compose.validate_copy()
        self.assertGreater(total, 14000)
        self.assertEqual(failures, [])


if __name__ == "__main__":
    unittest.main()
