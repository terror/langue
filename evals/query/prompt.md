Write a langue grammar for an issue tracker's search queries in `grammar.langue` in the current directory.

- A field is a name made of lowercase letters, digits, underscores and dots, starting with a letter or underscore, such as `status` or `author.name`.
- Values are numbers such as `3` or `2.5`, strings in double quotes with backslash escapes, `true` and `false`.
- Comparisons are `=`, `!=`, `<`, `<=`, `>` and `>=`, such as `priority >= 2`.
- `field in [value, ...]` tests membership, such as `status in ["open", "blocked"]`. The list may be empty.
- `not`, `and` and `or` combine conditions. Comparisons and `in` bind tighter than `not`, `not` binds tighter than `and`, and `and` binds tighter than `or`.
- Parentheses group conditions.
- A query is a single condition.
