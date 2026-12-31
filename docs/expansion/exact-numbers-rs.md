# Exact numbers in Rust arithmetic

An exact number contains no measurement: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant such as pi or
ln 10. Round it to the float type once only. This check protects the initial scope
without changing existing library numbers or public behavior.

## Arithmetic rule

a. Write a fraction as two integers and one division in the float type, such as
   `1.0 / 3.0`, never rounded decimal text such as `0.3333333333333333`.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the single
   fraction `3/2`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
   for `1/3`. Use `pow` with one constant for another fixed `p/q`.
e. Take mathematical constants from `core::f64::consts` or `core::f32::consts`.
   Otherwise use one constant with 17 significant digits and its exact formula
   in a comment. A number defined by a standard retains all its digits.
f. Write powers of ten as `1eN` with nonnegative `N`. Divide rather than using
   a negative power: `x / 1e7`.
g. A measured, fitted or chosen number is not exact. Write it as its source
   prints it and mark it `cited`.

## Checker and marks

Run `python3 -I tools/check_exact_numbers.py --self-test`, then
`python3 -I tools/check_exact_numbers.py`. The gate fragment runs both commands.
The checker uses the exact decimal rational value, not a binary float conversion.
It accepts integers and fractions whose reduced denominator is a power of two.
It excludes comments, strings, raw strings and character literals, distinguishes
lifetimes, and stops before a code line `#[cfg(test)]`. Integer literals, base
literals, tuple indices, ranges and integer method calls are not decimal floats.

A permission mark must start the contents of a real `//` comment. Whitespace
before the mark is allowed. Every colon mark requires nonempty explanatory text.

- `// cited: <source>` permits numbers on that line. Use only for measured,
  fitted or chosen numbers, citing their documentation.
- `// cited-begin: <source>` through `// cited-end` permits a cited block.
- `// exact-ok: <reason>` permits a tolerance or algorithm limit on that line,
  never a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table
  of mathematical constants from rule e. Give the formula or generator as the reason.

The checker validates syntax and decimal values; reviewers must verify the meaning
of each mark and the arithmetic rules above. A missing scoped file fails the check.
An unmarked decimal fails with its path, line number and original literal spelling.

## Initial scope

`tools/exact_scope.txt` lists 23 existing hand-written Rust source files, sorted
by repository path. They pass unchanged. Generated sources are excluded: a folder
named `generated`, or a first comment declaring that a tool writes the file, marks
a generated source. The tracked Rust source audit found 24 files and no such
generated source.

The following source remains outside the scope for a later task:

| Source file | Refused decimal literals |
| --- | ---: |
| `src/conformity_nodes.rs` | 16 |

No existing library number is corrected by this task. A task adding a source file
with new functions also adds its path to `tools/exact_scope.txt`.
