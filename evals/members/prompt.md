Write a langue grammar named `members` for a small language with namespaces and enums, in `grammar.langue` in the current directory. Resolve names with langue's name resolution.

- A program is a list of items:
  - `namespace name { items }`
  - `enum name { a, b, c }`, with zero or more variants separated by commas and an optional trailing comma
  - `fn name(a, b) = expr;`, with zero or more parameters
  - `const name = expr;`
  - `print expr;`
- Expressions are:
  - integers
  - names
  - paths such as `math::trig::sin` and `color::red`
  - calls such as `f(1, 2)`, including calls of paths such as `math::square(2)`
  - parentheses
  - `+`, `-`, `*` and `/`, with the usual precedence and left associativity
- Names are lowercase letters, digits and underscores, starting with a letter or underscore. Whitespace is insignificant, and `#` starts a comment that runs to the end of the line.
- Namespaces, enums and functions are visible throughout the namespace or program that contains them, including before their definition. Constants are visible after their definition.
- Inside a namespace, its items can be used unqualified. Outside, they can only be reached through a path such as `math::pi`. Enum variants can only be reached through a path such as `color::red`.
- Parameters are visible only in the function's body.
- Using a name that isn't visible, or a path member that doesn't exist, such as `math::tau` when `math` has no `tau`, is an error.
