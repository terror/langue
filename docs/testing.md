`langue test` checks a grammar against test fixtures. A fixture file holds test cases, each a piece of source text and what the grammar should do with it:

```sh
langue test calc.langue tests/*.test
```

## Fixtures

A fixture for the calculator from [Grammars](/docs/grammars):

```text
=== addition
let x = 1 + 2;

--- tree
ROOT@0..15
  Program@0..14
    Statement@0..14
      'let'@0..3 "let"
      whitespace@3..4 " "
      name@4..5 "x" [def variable]
      whitespace@5..6 " "
      '='@6..7 "="
      whitespace@7..8 " "
      Binary@8..13
        Number@8..9
          number@8..9 "1"
        whitespace@9..10 " "
        '+'@10..11 "+"
        whitespace@11..12 " "
        Number@12..13
          number@12..13 "2"
      ';'@13..14 ";"
  whitespace@14..15 "\n"

=== spacing
let   x =  1;

--- format
let x = 1;

=== undefined variable
let x = y;

--- diagnostics
1:9: error: undefined variable `y`
```

A case starts with a line `=== ` followed by the case's name. The lines after it, up to the next header line, are the source text. Sections follow the source, each starting with `--- tree`, `--- format` or `--- diagnostics`. Every section is optional, and they can come in any order.

A section's text runs until the next header line. Trailing blank lines are dropped and each remaining line ends with a newline, so blank lines can separate sections. This means source text always ends with a single newline.

A line of the form `--- name`, a single word after `--- `, is always a section header, and an unknown name is an error. A line with several words after `--- `, such as the Lua comment `--- returns the foo`, is ordinary text. Lines before the first case must be blank.

## Sections

`tree` is the syntax tree, as printed by `langue parse`, followed by any parse errors.

`format` is the source after formatting, as printed by `langue format`. If the source can't be formatted, the section holds the errors instead, written as in `diagnostics`.

`diagnostics` lists every diagnostic for the source, such as parse errors and undefined names, one per line as `line:column: severity: message`. Lines and columns count from 1. A case without a `diagnostics` section expects no diagnostics.

## Names

Comments in the source can mark names as definitions or references. A marker is a comment on a line of its own, with carets under a name on the closest line above it that isn't a marker:

```text
=== variables
let x = 1;
#   ^ def x
let y = x + x;
#   ^ def
#       ^ ref x
#           ^ ref x
```

`def` checks that the name is a definition, and `ref` that it's a reference. A label after `def` names the definition, and a label after `ref` checks that the reference resolves to the definition with that label.

Markers are written in the grammar's own comment syntax: any trivia token works, as long as it starts with a delimiter such as `#`, `//` or `--`, followed by carets, `def` or `ref`, and an optional label. All the carets must be under the same token. Since the delimiter takes up the start of the line, a name in the first column can't be marked. A comment on a line of its own whose text starts with carets is always a marker: if the carets aren't followed by `def` or `ref` and at most one label, as in `# ^ deff`, the case fails with an error giving the marker's position.

## Properties

Every case is also checked for properties that should hold for any grammar:

- The syntax tree's text is exactly the source text.
- If the source has no parse errors, it can be formatted.
- Formatting is idempotent: formatting the formatted text changes nothing.
- Formatting preserves tokens: the formatted text has the same tokens as the source, apart from whitespace.

## Updating expectations

`--bless` rewrites the `tree`, `format` and `diagnostics` sections of each case with what the grammar actually produces, and adds a `diagnostics` section to cases that have diagnostics but no section for them:

```sh
langue test --bless calc.langue tests/*.test
```

Everything else in the file, including source text, names, markers and blank lines, is left as it is. To snapshot a new case, add empty sections and bless it. Review the changes before committing them. Marker and property failures can't be blessed, and are still reported.

## Results

`langue test` prints nothing when every case passes. Otherwise, it prints each failing check, with a unified diff from the expected text to the actual text, and exits with status 1:

```text
error: case `spacing` in `tests/calc.test`: format output does not match
--- expected
+++ actual
@@ -1 +1 @@
-let x = 1;
+let x=1;
```

## From Rust

Fixtures can run in `cargo test` too:

```rust
#[test]
fn fixtures() {
  let language = include_str!("../calc.langue")
    .parse::<langue::Language>()
    .unwrap();

  let fixture = include_str!("addition.test")
    .parse::<langue::Fixture>()
    .unwrap();

  for case in &fixture.cases {
    assert_eq!(case.run(&language), Vec::new(), "{}", case.name);
  }
}
```

`langue test` only knows the grammar, so diagnostics from your own checks don't appear in it. `run_with` also runs a `Hooks` implementation, such as `Checks`, and compares its diagnostics with the `diagnostics` section, and `Fixture::bless_with` writes them when blessing:

```rust
for case in &fixture.cases {
  assert_eq!(case.run_with(&language, &checks()), Vec::new(), "{}", case.name);
}
```
