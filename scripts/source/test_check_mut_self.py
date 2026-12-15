import unittest

from check_mut_self import method_names
from rust_tokens import tokenize


def names(text):
    return [name for name, _ in method_names(tokenize(text))]


class MethodTests(unittest.TestCase):
    def test_mut_self_method_is_found(self):
        self.assertEqual(names("impl S { pub fn run(&mut self, op: u8) {} }"), ["run"])

    def test_lifetime_on_self_reference_is_found(self):
        self.assertEqual(names("impl S { fn run(&'a mut self) {} }"), ["run"])

    def test_multi_line_signature_is_found(self):
        self.assertEqual(names("impl S {\n fn run(\n &mut self,\n x: u8,\n ) {}\n}"), ["run"])

    def test_generic_method_is_found(self):
        self.assertEqual(names("impl S { fn run<T: Into<u8>>(&mut self) {} }"), ["run"])

    def test_shared_self_is_not_reported(self):
        self.assertEqual(names("impl S { fn get(&self) -> u8 { 1 } }"), [])

    def test_owned_self_is_not_reported(self):
        self.assertEqual(names("impl S { fn finish(mut self) -> S { self } }"), [])

    def test_mut_reference_to_other_parameter_is_not_reported(self):
        self.assertEqual(names("fn f(data: &mut Vec<u8>) {}"), [])

    def test_mut_self_in_a_method_call_is_not_reported(self):
        self.assertEqual(names("fn f() { g(&mut self); }"), [])

    def test_line_is_reported(self):
        found = method_names(tokenize("\n\nimpl S { fn run(&mut self) {} }"))
        self.assertEqual(found, [("run", 3)])


class TraitImplTests(unittest.TestCase):
    def test_trait_impl_mut_self_is_not_reported(self):
        self.assertEqual(names("impl eframe::App for X { fn ui(&mut self, u: u8) {} }"), [])

    def test_generic_io_trait_impl_mut_self_is_not_reported(self):
        self.assertEqual(names("impl<W: Write> io::Write for Sink<W> { fn write(&mut self, b: &[u8]) {} }"), [])

    def test_inherent_impl_mut_self_is_reported(self):
        self.assertEqual(names("impl<T> S<T> { fn run(&mut self) {} }"), ["run"])

    def test_renamed_receiver_is_not_matched(self):
        # The token match is strict: only `self` counts, so `this: &mut Self` is outside the check.
        self.assertEqual(names("impl S { fn run(this: &mut Self) {} }"), [])
        self.assertEqual(names("impl T for S { fn run(this: &mut Self) {} }"), [])

    def test_inherent_method_after_trait_impl_is_reported(self):
        text = "impl T for S { fn ui(&mut self) {} }\nimpl S { fn run(&mut self) {} }"
        self.assertEqual(names(text), ["run"])

    def test_method_of_inherent_impl_nested_in_trait_impl_is_reported(self):
        text = "impl T for S { fn ui(&mut self) { impl R { fn run(&mut self) {} } } }"
        self.assertEqual(names(text), ["run"])

    def test_for_in_where_clause_does_not_make_inherent_impl_a_trait_impl(self):
        self.assertEqual(names("impl<F> S<F> where F: for<'a> Fn(&'a u8) { fn run(&mut self) {} }"), ["run"])


if __name__ == "__main__":
    unittest.main()
