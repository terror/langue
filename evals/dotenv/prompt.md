Write a langue grammar for `.env` files in `grammar.langue` in the current directory.

- Each line is blank, a comment, or an assignment such as `KEY=value`.
- A key starts with a letter or underscore, followed by letters, digits and underscores.
- An assignment may start with `export`, such as `export KEY=value`.
- A value is empty, unquoted, in single quotes, or in double quotes with backslash escapes. Unquoted values can't contain whitespace, quotes or `#`, but may contain `=`, such as `URL=postgres://foo?bar=baz`.
- `#` starts a comment that runs to the end of the line, on a line of its own or after a value.
- Spaces and tabs may appear around keys and values, but there is at most one assignment per line.
