import unittest

from planning import parse_frontmatter, parse_value


class ParseValueTests(unittest.TestCase):
    def test_null_forms(self):
        self.assertIsNone(parse_value(" null"))
        self.assertIsNone(parse_value(" null  # or a value"))
        self.assertIsNone(parse_value(" ~"))

    def test_empty_list(self):
        self.assertEqual(parse_value(" []  # e.g. [EPIC-001]"), [])

    def test_list_with_comment(self):
        self.assertEqual(parse_value(" [EPIC-001, EPIC-002]  # links"), ["EPIC-001", "EPIC-002"])

    def test_quoted_string(self):
        self.assertEqual(parse_value(' "A title"'), "A title")

    def test_plain_with_comment(self):
        self.assertEqual(parse_value(" MS-001  # or null"), "MS-001")


class ParseFrontmatterTests(unittest.TestCase):
    def test_parses_block_and_ignores_body(self):
        text = '---\nid: BUG-001\ntitle: "Broken"\nblocked_by: []\n---\n\n# Body: not data\n'
        self.assertEqual(parse_frontmatter(text),
                         {"id": "BUG-001", "title": "Broken", "blocked_by": []})

    def test_missing_block_raises(self):
        with self.assertRaises(ValueError):
            parse_frontmatter("# No frontmatter\n")


if __name__ == "__main__":
    unittest.main()
