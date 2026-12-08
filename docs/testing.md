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

A line starting with `--- ` that isn't followed by a section name is ordinary text, so comments such as `--- foo` can appear in source. Lines before the first case must be blank.

## Sections

`tree` is the syntax tree, as printed by `langue parse`, followed by any parse errors.

`format` is the source after formatting, as printed by `langue format`. If the source can't be formatted, the section holds the errors instead, written as in `diagnostics`.

`diagnostics` lists every diagnostic for the source, such as parse errors and undefined names, one per line as `line:column: severity: message`. Lines and columns count from 1. A case without a `diagnostics` section expects no diagnostics.

## Properties

Every case is also checked for properties that should hold for any grammar:

- The syntax tree's text is exactly the source text.
- If the source has no parse errors, it can be formatted.
- Formatting is idempotent: formatting the formatted text changes nothing.
- Formatting preserves tokens: the formatted text has the same tokens as the source, apart from whitespace.

## Results

`langue test` prints nothing when every case passes. Otherwise, it prints each failing check with the expected and actual text, and exits with status 1.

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
