import json
import unittest

import website


class CatalogTest(unittest.TestCase):
    def test_domains_and_groups_cover_the_catalog_in_order(self):
        library = website.catalog()
        self.assertEqual(len(library["domains"]), len(website.DOMAINS))
        number = 1
        for domain in library["domains"]:
            self.assertEqual(domain["first"], number)
            self.assertEqual(sum(count for _, count in domain["groups"]), domain["count"])
            number += domain["count"]
        self.assertEqual(number - 1, len(library["names"]))

    def test_every_domain_and_group_has_its_copy(self):
        copy = json.loads((website.SITE / "copy.json").read_text(encoding="utf-8"))
        for domain in website.catalog()["domains"]:
            self.assertIn(f"domain.{domain['key']}", copy)
            for k in range(1, len(domain["groups"]) + 1):
                self.assertIn(f"group.{domain['key']}.{k}", copy)


class RenderTest(unittest.TestCase):
    def test_copy_is_escaped_and_raw_values_are_not(self):
        page = website.render("<p>{{a}}</p><script>{{=b}}</script>", {"a": "R&D <1>"}, {"b": "[1,2]"})
        self.assertEqual(page, "<p>R&amp;D &lt;1&gt;</p><script>[1,2]</script>")

    def test_an_unknown_key_stops_the_build(self):
        with self.assertRaises(SystemExit):
            website.render("{{missing}}", {}, {})


if __name__ == "__main__":
    unittest.main()
