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


if __name__ == "__main__":
    unittest.main()
