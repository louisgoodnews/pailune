import unittest

from check_nesting import function_depths
from rust_tokens import tokenize


def depths(text):
    return {name: deepest for name, _, deepest in function_depths(tokenize(text))}


class DepthTests(unittest.TestCase):
    def test_two_levels_are_allowed(self):
        self.assertEqual(depths("fn f() { if a { for x in y { } } }"), {"f": 2})

    def test_three_levels_are_reported(self):
        self.assertEqual(depths("fn f() { if a { for x in y { while b { } } } }"), {"f": 3})

    def test_each_control_word_counts(self):
        for word in ("match v { _ => {} }", "loop { }", "unsafe { }", "while a { }"):
            self.assertEqual(depths(f"fn f() {{ {word} }}"), {"f": 1}, word)

    def test_else_if_chain_is_not_nested(self):
        text = "fn f() { if a { } else if b { } else if c { } else { } }"
        self.assertEqual(depths(text), {"f": 1})

    def test_closure_with_block_body_counts(self):
        text = "fn f() { if a { v.iter().for_each(|x| { if x { } }); } }"
        self.assertEqual(depths(text), {"f": 3})

    def test_closure_with_expression_body_does_not_count(self):
        text = "fn f() { if a { v.map(|x| x + 1) } }"
        self.assertEqual(depths(text), {"f": 1})

    def test_closure_bar_after_operator_is_a_closure(self):
        text = "fn f() { let g = |x| { if x { } }; }"
        self.assertEqual(depths(text), {"f": 2})

    def test_nested_fn_item_starts_its_own_count(self):
        text = "fn outer() { if a { fn inner() { if b { if c { } } } } }"
        self.assertEqual(depths(text), {"outer": 1, "inner": 2})

    def test_control_in_if_condition_closure_counts_once_per_block(self):
        text = "fn f() { if v.iter().any(|x| { x > 1 }) { } }"
        self.assertEqual(depths(text), {"f": 1})

    def test_impl_for_is_not_a_loop(self):
        text = "impl Tr for S { fn f(&self) { if a { } } }"
        self.assertEqual(depths(text), {"f": 1})

    def test_for_with_higher_ranked_bound_is_not_a_loop(self):
        text = "fn f<F>(g: F) where F: for<'a> Fn(&'a u8) { if a { } }"
        self.assertEqual(depths(text), {"f": 1})

    def test_declaration_without_body_is_skipped(self):
        self.assertEqual(depths("trait T { fn f(&self); }"), {})

    def test_struct_literal_braces_are_not_control(self):
        self.assertEqual(depths("fn f() { let s = S { a: 1 }; if s.a { } }"), {"f": 1})

    def test_braces_in_strings_do_not_count(self):
        self.assertEqual(depths('fn f() { let s = "if { for {"; }'), {"f": 0})


if __name__ == "__main__":
    unittest.main()
