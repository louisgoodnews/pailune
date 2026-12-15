import unittest

from rust_tokens import tokenize


def values(text):
    return [value for _, value, _ in tokenize(text)]


class TokenizeTests(unittest.TestCase):
    def test_brackets_and_keywords(self):
        self.assertEqual(values("if a { b }"), ["if", "a", "{", "b", "}"])

    def test_line_comment_is_dropped(self):
        self.assertEqual(values("a // if {\nb"), ["a", "b"])

    def test_nested_block_comment_is_dropped(self):
        self.assertEqual(values("a /* x /* { */ { */ b"), ["a", "b"])

    def test_braces_inside_string_are_one_token(self):
        self.assertEqual(values('let s = "{ if }";'), ["let", "s", "=", '"{ if }"', ";"])

    def test_escaped_quote_in_string(self):
        self.assertEqual(values(r'"a\"{" b'), [r'"a\"{"', "b"])

    def test_raw_string_with_hashes(self):
        self.assertEqual(values('r#"a "{" b"# c'), ['r#"a "{" b"#', "c"])

    def test_lifetime_and_char_are_told_apart(self):
        kinds = [kind for kind, _, _ in tokenize("&'a x = 'c';")]
        self.assertEqual(kinds, ["punct", "life", "ident", "punct", "lit", "punct"])

    def test_escaped_quote_char(self):
        self.assertEqual(values("'\\'' x"), ["'\\''", "x"])

    def test_two_char_punctuation(self):
        self.assertEqual(values("a -> b || c"), ["a", "->", "b", "||", "c"])

    def test_line_numbers_count_newlines(self):
        tokens = tokenize("a\n/* x\n y */\nb")
        self.assertEqual([line for _, _, line in tokens], [1, 4])


if __name__ == "__main__":
    unittest.main()
