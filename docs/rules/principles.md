# Core principles

These ten principles override any other rule that seems to conflict with them. Each one has a
test you can apply during review.

## 1. Never nest code

- A function body MUST NOT nest control blocks deeper than two levels. *(review)*
- Control blocks are `if`, `match`, `for`, `while`, `loop`, `unsafe` and closures with a block body.
- Reduce depth by early return, `let ... else`, `?`, or extracting the inner block into a named function.

## 2. Build code data oriented

- Data is defined first, as plain structs and enums. Behaviour is written after, over that data.
- Group data by how it is accessed. Data read together lives together.
- Prefer IDs and indices over references between records, and prefer flat collections over trees of boxes.

## 3. Build code function oriented

- Logic is written as functions that take data in and return data out.
- Functions SHOULD be pure: the same input gives the same output, and nothing global is read or written.
- Side effects (I/O, clocks, randomness) are pushed to the edges of the program, in `main.rs` or a thin adapter module.

## 4. No OOP

- Structs are data containers. They hold fields and nothing else.
- An `impl` block MAY contain constructors (`new`, `from_*`) and standard trait implementations (`Default`, `From`, `Display`). *(review)*
- An `impl` block MUST NOT contain methods that hold, mutate or hide state, such as `&mut self` methods. Exception: a trait impl (`impl Trait for Type`) whose signature the trait fixes, such as `eframe::App` or `io::Read`/`io::Write`, is exempt, because the trait, not the code, decides the signature. *(review)*
- Behaviour that operates on a struct is a free function that takes it as an argument.
- Traits MUST NOT be used as stateful object hierarchies or trait objects that carry state. *(review)*

## 5. Build code highly modular, with maximum flexibility

- Each module depends on the smallest surface it needs. Pass dependencies in as arguments, not as globals.
- Behaviour that may vary is a parameter: a function, a generic bound, or a config struct. Hard-coded choices are a defect.
- Config is data. Load it at the edge and pass it down.

## 6. Use early returns over nesting

- Guard clauses come first. Handle the error or the exceptional case, return, then continue with the main path.
- The main path SHOULD be the least indented part of the function.

## 7. Build reusable code

- Before writing a helper, search for an existing one in the crate. Reuse beats a second copy.
- Reusable code is generic over its inputs and has no knowledge of its caller.
- Duplicated logic in two places is a defect once it appears a third time. Extract it then, not earlier.

## 8. Split code up early

- Split a function into named functions when it grows past one screen or needs a comment to explain a section.
- Split a file into modules when it has more than one purpose.
- Split a module into a crate when it has its own dependencies or could be reused elsewhere.

## 9. Keep files short, and put tests in `tests/`

- Every `.rs` file MUST NOT exceed 150 lines, counting comments and blank lines. *(script)*
- Modules and crates have no line limit. They grow by adding files, each within the limit. *(review)*
- Each module MUST have a `tests/` subdirectory with its tests. Unit tests live there, not inline. *(review)*
- Each crate MUST have a `tests/` directory at its root for integration tests. *(review)*
- The layout is shown in [rust.md](rust.md#modules-and-tests).

## 10. Everything is single purpose

- Each function, file, module and crate does one thing.
- Test for it: describe the item in one sentence with no "and", "also", "or", "then" or "plus". If the sentence needs one, split the item.
