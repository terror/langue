Write a langue grammar named `interp` for a small language with string interpolation, in `grammar.langue` in the current directory.

- A program is a list of statements, `let name = expr;` and `say expr;`.
- Expressions are:
  - integers
  - names, which are lowercase letters, digits and underscores starting with a letter or underscore
  - strings
  - parentheses
  - `+`, which is left associative
- A string is in double quotes and may span lines. Inside it:
  - `\"`, `\\`, `\$` and `\n` are escapes. Any other backslash is an error.
  - `${expr}` interpolates an expression. The expression may contain strings with interpolations of their own, such as `"a ${ "b ${c}" } d"`. An empty `${}` is an error.
  - Everything else is text, including `{`, `}` and a `$` that isn't followed by `{`.
- Whitespace inside a string is part of its text. Outside strings, whitespace is insignificant, and `#` starts a comment that runs to the end of the line.
- Each interpolation should be a node in the syntax tree, separate from the text around it.
