import unittest

from check_source import ITEM, KIND_WORDS, has_doc


class ItemPatternTests(unittest.TestCase):
    def test_public_function(self):
        self.assertEqual(ITEM.match("pub fn greeting() -> u8 {").groups(), ("fn", "greeting"))

    def test_restricted_const_fn(self):
        self.assertEqual(ITEM.match("pub(crate) const fn size() {").groups(), ("fn", "size"))

    def test_struct_and_enum(self):
        self.assertEqual(ITEM.match("struct Header {").groups(), ("struct", "Header"))
        self.assertEqual(ITEM.match("pub enum Mode {").groups(), ("enum", "Mode"))

    def test_indented_lines_are_not_top_level(self):
        self.assertIsNone(ITEM.match("    fn nested() {"))

    def test_every_kind_has_a_word(self):
        for kind in ("fn", "struct", "enum", "trait", "type", "const", "static"):
            self.assertIn(kind, KIND_WORDS)


class HasDocTests(unittest.TestCase):
    def test_doc_directly_above(self):
        self.assertTrue(has_doc(["/// Docs.", "fn a() {}"], 1))

    def test_doc_above_attribute(self):
        self.assertTrue(has_doc(["/// Docs.", "#[must_use]", "fn a() {}"], 2))

    def test_missing_doc(self):
        self.assertFalse(has_doc(["let x = 1;", "fn a() {}"], 1))

    def test_blank_line_breaks_the_doc(self):
        self.assertFalse(has_doc(["/// Docs.", "", "fn a() {}"], 2))


if __name__ == "__main__":
    unittest.main()
