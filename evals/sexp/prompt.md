Write a langue grammar for S-expressions in `grammar.langue` in the current directory.

- An atom is an integer such as `42` or `-7`, a symbol, or a string.
- A symbol is made of letters, digits and the characters `-+*/<>=!?_`, and doesn't start with a digit, such as `define`, `set!` or `<=`.
- A string is in double quotes and may contain backslash escapes, such as `"a \"b\""`.
- A list is zero or more expressions in parentheses, such as `(+ 1 2)` or `()`.
- `'` before an expression quotes it, such as `'(1 2)`.
- A file is zero or more expressions.
- Whitespace separates expressions, and `;` starts a comment that runs to the end of the line.
