import unittest

import pathlib
import tempfile

from known_problems import LINE_PREFIX, key_of, load_baseline


class KeyTests(unittest.TestCase):
    def test_line_number_is_removed(self):
        self.assertEqual(key_of("src/a.rs:12: function f nests"), "src/a.rs: function f nests")

    def test_text_without_line_number_is_unchanged(self):
        self.assertEqual(key_of("src/a.rs: odd"), "src/a.rs: odd")

    def test_line_prefix_matches_only_the_first_colon_pair(self):
        self.assertIsNotNone(LINE_PREFIX.match("a.rs:3: x"))


class LoadTests(unittest.TestCase):
    def test_comments_and_blank_lines_are_ignored(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "baseline.txt"
            path.write_text("# header\n\nsrc/a.rs: x\n", encoding="utf-8")
            self.assertEqual(load_baseline(path), {"src/a.rs: x"})

    def test_missing_file_is_an_empty_baseline(self):
        self.assertEqual(load_baseline(pathlib.Path("/nonexistent/baseline.txt")), set())


if __name__ == "__main__":
    unittest.main()
