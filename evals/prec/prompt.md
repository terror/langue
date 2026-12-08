Write a langue grammar named `prec` for an expression language, in `grammar.langue` in the current directory.

- A program is a list of expressions, each followed by `;`.
- Atoms are integers, names (lowercase letters, digits and underscores, starting with a letter or underscore) and parenthesized expressions.
- Operators, from loosest to tightest:
  1. `||`, left associative
  2. `&&`, left associative
  3. `==`, `!=`, `<`, `<=`, `>` and `>=`, left associative, so `a < b == c` is `(a < b) == c`
  4. `+` and `-`, left associative
  5. `*`, `/` and `%`, left associative
  6. prefix `-` and `!`
  7. `^`, right associative. It binds tighter than prefix operators, so `-2 ^ 2` is `-(2 ^ 2)`, but its right operand may be a prefix expression, as in `2 ^ -1`.
  8. calls such as `f(a, b)`, with zero or more arguments, and indexing such as `a[i]`. Both can follow any expression and repeat, as in `f(x)[0](y)`.
- Whitespace is insignificant, and `#` starts a comment that runs to the end of the line.
- The syntax tree must show the grouping: every operator application, call and index is a node whose children are its operands and operator tokens.
