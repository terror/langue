---
name: langue
description: Write, check and test langue grammars (.langue files), which langue turns into a parser, formatter and language server. Use when creating or editing a .langue grammar, when langue check or langue parse reports an error, or when adding a language to langue.
---

# Writing langue grammars

A langue grammar is one `.langue` file. langue compiles it at runtime into a lossless, error-recovering parser, a formatter and a language server, so a grammar can be tried as soon as it's written. Work in small steps and run the tools after each one.

## Workflow

1. Write a few inputs first, covering the constructs that matter, as cases in a fixture file such as `tests/basic.test`. For the calculator grammar below:

   ```text
   === addition
   let x = 1 + 2;

   === missing value
   let x = ;

   --- diagnostics
   1:9: error: expected one of `'('`, `'-'`, `number`, `name`, found `;`
   ```

   A case starts with `=== name` and its source runs to the next `---` section or case. Sections are optional: `--- tree` is the expected output of `langue parse`, `--- format` is the expected output of `langue format`, and `--- diagnostics` lists expected diagnostics as `line:column: severity: message`. A case without `--- diagnostics` expects none.

2. Write the grammar: the header, tokens and trivia, then rules from the top down. Start with a small subset of the language and grow it.
3. Check the grammar after every edit:

   ```sh
   langue check --format json foo.langue
   ```

   Each diagnostic has a `code`, a `message`, a `range` with lines and columns, and often a `help` that says how to fix it. Fix errors before warnings. The exit status is 1 while there are errors.

4. Parse each input and read the tree:

   ```sh
   langue parse foo.langue input.txt
   ```

   This prints the syntax tree and exits with status 1 if the input has syntax errors, which are reported with lines and columns. Check that each construct produces the node you expect, with the fields you expect. Parse errors name the token that was found, such as ``found `key` `12` ``, which shows how the lexer split the text. Once a tree is right, add an empty `--- tree` section to the case and fill it in with `langue test --bless foo.langue tests/*.test`, so it can't change by accident. `--bless` rewrites `tree`, `format` and `diagnostics` sections with the actual output, so review what it writes.

5. Run the fixtures:

   ```sh
   langue test foo.langue tests/*.test
   ```

   Besides the sections, every case is checked for properties that should hold for any grammar: the tree covers the source exactly, and formatting succeeds, is idempotent and keeps the same tokens. `langue test` prints nothing and exits with status 0 when everything passes.

6. Generate random programs from the grammar and read them:

   ```sh
   langue sample --count 5 foo.langue
   ```

   Each sample parses without errors, so a sample that isn't valid in the language means the grammar accepts too much. `--depth` limits nesting and `--seed` repeats a run.

7. Look at `langue format foo.langue input.txt` for a few inputs. The formatter only changes whitespace trivia, so output that looks wrong usually means a missing trivia token or a token that should be trivia.
8. Add cases with mistakes, such as a missing closing bracket, and check that the parser recovers with a useful error and a tree that is still mostly right.
9. Add name resolution with `@def`, `@ref` and `@scope` once the syntax is stable, then try the language server with `langue serve foo.langue` in an editor.

To let an agent read and write programs in a finished language, run `langue mcp foo.langue` as an MCP server. Its tools check, parse, format and sample programs, list completions at an offset, resolve names, and describe the language.

To start a Rust project around a new language, with a grammar, a typed syntax tree API, a test and CI, run `langue new name`.

Commit to a structure early: every rule is a node in the tree and every label is a field, and the generated Rust API and Tree-sitter grammar follow them.

## Grammar shape

```langue
grammar calc;

kind variable: sequential;

token number = /[0-9]+/ @highlight(number);
token name = /[a-z]+/;
trivia whitespace = /\s+/;
trivia comment = /#[^\n]*/ @highlight(comment);

Program = Statement*;

Statement = 'let' name:name @def(variable) '=' value:Expr ';';

Expr =
  | Number: number
  | Variable: name @ref(variable)
  | Paren: '(' inner:Expr ')'
  | Binary: lhs:Expr op:('+' | '-') rhs:Expr @prec(1, left)
  | Binary: lhs:Expr op:('*' | '/') rhs:Expr @prec(2, left)
  | Negate: '-' operand:Expr @prec(3, prefix);
```

- The first rule is where parsing starts, unless another rule has `@entry`.
- Literals such as `'let'` are tokens too and need no definition.
- `Name: ...` before an alternative names the node it produces. `name:element` names a field.
- `@inline` on a rule adds its children to the parent instead of making a node, which is useful for rules that only group alternatives, such as `Item @inline = Function | Let;`.

See [references/grammar.md](references/grammar.md) for the full syntax and every annotation.

## Common problems

Read [references/pitfalls.md](references/pitfalls.md) when a diagnostic or a tree is surprising. The most common causes are:

- **A token wins that shouldn't.** The lexer runs before the parser and takes the longest match. On a tie, literals beat tokens and earlier tokens beat later ones. Put more specific tokens first.
- **A keyword can't be a name.** Mark the name token `@contextual`.
- **`left_recursion`.** Use repetition, such as `Item (',' Item)*`, or labeled alternatives with `@prec` for operators.
- **`ambiguous_alternatives` or `ambiguous_repetition`.** The parser chooses by looking ahead at tokens. Merge alternatives that begin the same way, remove optional elements that an enclosing rule already accepts, or add `@greedy` to a repetition that should always continue.
- **Whitespace is part of a token in a mode.** Trivia is only active in `default` unless it lists other modes with `@mode`.
