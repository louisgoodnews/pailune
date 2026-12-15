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


if __name__ == "__main__":
    unittest.main()
