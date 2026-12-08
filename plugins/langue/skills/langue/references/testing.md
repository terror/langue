# Testing grammars

`langue test` runs Markdown test suites against a grammar:

```sh
langue test calc.langue tests/*.md
```

It prints nothing and exits with status 0 when every case passes. Otherwise it prints each failure, with a diff from the expected text to the actual text, and exits with status 1.

## Suites

A suite is a Markdown file. Prose is ignored, so a suite can explain what it tests.

````markdown
# calc

## Variables

```calc
let x = 1;
#   ^ def x
let y = x + 2;
#       ^ ref x
```

## Spacing

```calc
let   x =  1;
```

```calc formatted
let x = 1;
```

## Negation

```calc
let x = -1;
```

```tree
ROOT@0..12
  Program@0..11
    Statement@0..11
      'let'@0..3 "let"
      whitespace@3..4 " "
      name@4..5 "x" [def variable]
      whitespace@5..6 " "
      '='@6..7 "="
      whitespace@7..8 " "
      Negate@8..10
        '-'@8..9 "-"
        Number@9..10
          number@9..10 "1"
      ';'@10..11 ";"
  whitespace@11..12 "\n"
```

## Undefined variable

```calc
let x = y;
#       ^ error: undefined variable `y`
```

## Missing value

```calc
let x = ;
```

```diagnostics
1:9: error: expected one of `'('`, `'-'`, `number`, `name`, found `;`
```
````

- A code block tagged with the grammar's name, such as `calc`, is an input. Blocks with other tags, such as `sh`, are ignored.
- Headings name cases. A case's name includes the headings above it, such as `calc - Spacing`, and a heading with several inputs names each one by its line.
- A `tree` block right after an input is the expected output of `langue parse`, followed by any parse errors.
- A `calc formatted` block is the expected output of `langue format`.
- A `diagnostics` block lists the input's diagnostics that no assertion claims, one per line as `line:column: severity: message`. Without one, every diagnostic must be claimed by an assertion.

Every input is also checked for properties that should hold for any grammar: the tree covers the source exactly, and formatting succeeds, is idempotent and keeps the same tokens.

## Assertions

An assertion is a comment on a line of its own in the input, written in the grammar's own comment syntax, so the grammar needs a comment trivia token. Carets point at a token on the closest line above that isn't an assertion:

| Assertion | Checks that the token |
| --- | --- |
| `^ def` | is a definition. `^ def foo` names it `foo` for other assertions. |
| `^ ref` | is a reference. `^ ref foo` checks that it resolves to the definition named `foo`. |
| `^ definition foo` | goes to the definition named `foo` in an editor. |
| `^ error` | has an error whose range the carets cover exactly, such as the whole token it was found at. `^ error: message` checks the message, and `^ error[code]: message` the code too. |
| `^ warning` | has a warning, written like `error`. |
| `^ label: message` | has a secondary label on the next `error` or `warning`. |
| `^ hover: text` | shows `text` on hover. |
| `^ completion: foo, bar` | completes to exactly `foo` and `bar`. |
| `^ highlight: name` | is highlighted as `name`, such as `keyword` or `variable`. |

`error` and `warning` without carets match a diagnostic that starts on the line above. `help: text` without carets checks the help of the `error` or `warning` before it.

Since the comment delimiter takes up the start of the line, a token in the first column can't be marked.

## Error cases

Don't guess where errors land or what they say. Write the input, add an empty `diagnostics` block after it, run `langue test --bless`, and read what it wrote:

- One mistake often produces several errors as the parser recovers.
- An error at the end of a line points at the newline, and one at the end of the input points at the line after the last.

Keep such errors in the `diagnostics` block. Use `^ error` only for an error you want to pin to a token, and underline exactly the text it covers.

## Grammars

A `langue` block in a suite is a grammar. Its inputs are the blocks tagged with its name in the same section and the sections under it, and its own assertions check the grammar's diagnostics:

````markdown
```langue
grammar foo;
Bar = 'baz';
Qux = 'quux';
// warning[unused_rule]: unused rule `Qux`
```
````

Front matter names the grammar for the whole suite, relative to the suite, in place of the one given to `langue test`:

```markdown
---
grammar: ../calc.langue
---
```

## Blessing

`--bless` fills in expected blocks with what the grammar actually produces:

```sh
langue test --bless calc.langue tests/*.md
```

It rewrites every `tree`, `diagnostics` and `formatted` block, and adds a `diagnostics` block to inputs with diagnostics that no assertion claims. To snapshot an input, add an empty block after it and bless it. Assertions and properties can't be blessed, and their failures are still reported. Review what `--bless` writes before committing it.

## Fixtures

`langue test` also runs `.test` fixture files, where `=== name` starts a case and `--- tree`, `--- format` and `--- diagnostics` start its expected sections. Prefer Markdown suites for new tests.
