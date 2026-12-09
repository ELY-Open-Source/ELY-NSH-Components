import json
import re
import unittest

import catalog

SOURCE = catalog.SOURCE.read_text(encoding="utf-8")


class CatalogTest(unittest.TestCase):
    def test_counts_and_unique_names(self):
        entries = catalog.parse(SOURCE)
        self.assertEqual(len(entries), 2640)
        self.assertEqual(len({e["name"] for e in entries}), 2640)
        self.assertEqual(len({e["domain"] for e in entries}), 22)
        self.assertEqual(len({(e["domain"], e["subcategory"]) for e in entries}), 147)

    def test_matches_source_line_by_line(self):
        lines = SOURCE.splitlines()
        source_entries = [l for l in lines if re.match(r"^\d{4} ", l)]
        entries = catalog.parse(SOURCE)
        self.assertEqual(len(source_entries), len(entries))
        for line, e in zip(source_entries, entries):
            self.assertEqual(line.split(), [e["number"], e["name"], *e["zh"].split()])
            self.assertEqual(lines[e["line"] - 1], line)

    def test_generated_file_is_current(self):
        written = json.loads(catalog.TARGET.read_text(encoding="utf-8"))
        expected = [{k: e[k] for k in ("number", "name", "zh", "domain", "subcategory")} for e in catalog.parse(SOURCE)]
        self.assertEqual(written, expected)

    def test_rejects_duplicate_name(self):
        with self.assertRaisesRegex(ValueError, "duplicate names: Button"):
            catalog.parse(SOURCE.replace("0002  IconButton    ", "0002  Button        ", 1))

    def test_rejects_gap(self):
        with self.assertRaisesRegex(ValueError, "numbers"):
            catalog.parse(SOURCE.replace("0002  IconButton", "0003  IconButton", 1))

    def test_rejects_unknown_line(self):
        with self.assertRaisesRegex(ValueError, "unrecognized"):
            catalog.parse(SOURCE.replace("0001  Button", "0001 Button", 1))

    def test_rejects_wrong_subcategory_count(self):
        with self.assertRaisesRegex(ValueError, "按钮类"):
            catalog.parse(SOURCE.replace("## 通用 · 按钮类（12）", "## 通用 · 按钮类（13）", 1))


if __name__ == "__main__":
    unittest.main()
