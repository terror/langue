Every command except `new` takes a grammar. Commands that read an input file read standard input when the file is left out.

## new

```sh
langue new <name>
```

Creates a directory named `<name>` with a starter language project: a grammar for a small calculator language, an example file, a Rust crate that uses the [typed syntax tree API](/docs/rust-api) to parse files and print diagnostics, [test fixtures](/docs/testing), and a GitHub Actions workflow that runs the tests. The name must be lowercase letters, digits and underscores, starting with a letter. Afterwards, it prints the commands to run next, including `langue package vscode` to build an editor extension for the language (see [Packaging](/docs/packaging)). The project's `.gitignore` ignores the extension's output directory.

## check

```sh
langue check <grammar>
```

Checks a grammar for errors.

With `--format json`, diagnostics are printed to standard output as JSON for other tools to read. Each diagnostic has a `code` naming the check that found it, a `severity`, a `message`, an optional `help`, a `range` with the line, column and byte offset of its start and end, related `labels`, and `fixes` made of text edits. Lines and columns count from 1.

## parse

```sh
langue parse <grammar> [input]
```

Parses a file and prints its syntax tree. Each line shows a node or token, its byte range and, for tokens, its text. Syntax errors follow the tree, and are also reported with their lines and columns, after which `langue parse` exits with status 1.

With `--format json`, the output is a JSON object with the `diagnostics`, written as for `check`, and the `tree`. Each node in the tree has a `kind`, a `range` with the byte offsets of its `start` and `end`, and `children`. Each token has a `kind`, a `range` and its `text`.

## grep

```sh
langue grep <grammar> <pattern> [input]... [--format <format>]
```

Searches files for a pattern written in the language itself, and prints each match with its file, line and column. It fails if nothing matches. The pattern can contain metavariables, like `$name`, which match any single node or token, so in a Lua grammar `$f($x)` matches calls with arguments. Ellipses, like `$$$name`, match any number of neighbouring nodes and tokens, including none, so `f($a, $$$rest)` matches calls of `f` with one or more arguments. A metavariable used twice must match the same text both times, and `$_` and `$$$_` match anything without being named. With `--format json`, the matches are printed as one JSON object, with the path, range and text of each match and of each metavariable.

The pattern is parsed with the grammar, starting from each rule in turn, so it can be a whole statement, an expression or a single token, and matches only where the syntax tree agrees: `a + b` doesn't match inside `a + b * c`, which parses as `a + (b * c)`. Matches don't overlap: once a node matches, nodes inside it aren't searched. Patterns can't use metavariables in languages whose tokens can contain `$`.

## format

```sh
langue format <grammar> [input]
```

Formats a file and prints the result.

The formatter changes only whitespace trivia. It keeps line breaks, turns other whitespace between tokens into a single space, keeps at most one blank line, and indents lines inside brackets and blocks by two spaces for each level. A line that continues a node started on an earlier line keeps its indentation relative to that line. Tokens with no whitespace between them stay together.

Text with syntax errors isn't formatted. Neither is text whose tokens would change, such as when shrinking the spaces between two tokens makes them lex as one.

With `--format json`, the output is a JSON object with the `diagnostics`, written as for `check`, and the `formatted` text, which is `null` if the text couldn't be formatted.

## generate

```sh
langue generate <backend> <grammar> [--output <directory>]
```

Generates code from a grammar. The backend is `rust`, `tree-sitter`, `lark`, `gbnf`, `textmate` or `language-configuration`. With `--output`, the generated files are written to that directory. Without it, the single generated file is printed, which works for every backend except `tree-sitter`, which produces several files and needs `--output`.

## reduce

```sh
langue reduce [--generalize] <grammar> <input> -- <command>...
```

Shrinks a file while a command still accepts it, and prints the result. The command is run on each candidate, which it reads from standard input, and accepts it by exiting with status 0. The input must be accepted to begin with.

Candidates come from the syntax tree: deleting a node or token, deleting a pair of neighbouring elements, such as an item and its separator, and replacing a node with a smaller node from the same rule, such as an expression with one of its operands. If the input parses without errors, so does every candidate. The command is rerun until no candidate is smaller and accepted.

For example, to find a smaller file on which a compiler still crashes:

```sh
langue reduce calc.langue crash.calc -- sh -c '! calc /dev/stdin'
```

With `--generalize`, the shrunk file is then turned into a pattern for `grep`. Each node is replaced with 10 random programs sampled from its rule, and if the command accepts every one that parses, the node becomes a metavariable, like `$a`. Otherwise the node stays as it is and its children are tried. The pattern shows which parts of the file matter, so `[$a,$b]` means any two-element list does.

## rewrite

```sh
langue rewrite <grammar> <pattern> <replacement> [input]
```

Replaces each match of a pattern, written as for `grep`, with a replacement, and prints the result. Metavariables in the replacement are replaced with the text they matched, so in a Lua grammar `langue rewrite lua.langue 'assert($x)' 'check($x)'` renames calls. Every metavariable in the replacement must appear in the pattern.

Where the grammar has a bracketed form of an expression rule, like `'(' Expr ')'`, a replacement or a metavariable's text is wrapped in brackets when it would otherwise parse differently in its new place, so in a Lua grammar rewriting `$a:add($b)` to `$a + $b` turns `x * y:add(z)` into `x * (y + z)`. Brackets are added only where they are needed.

Names that the replacement declares are renamed when they would capture a name in a metavariable's text. With the grammar's `@def` and `@ref` annotations, `langue rewrite lua.langue 'print($x)' 'do local t = $x; print(t) end'` turns `print(t)` into `do local t1 = t; print(t1) end`. If a capture can't be fixed by renaming a name from the replacement, the captured references are reported and nothing is printed.

If the input parses without errors and the result doesn't, the errors are reported and nothing is printed.
## sample

```sh
langue sample <grammar> [--count <count>] [--depth <depth>] [--seed <seed>]
```

Prints random programs that parse without errors, one per line. `--count` sets how many, 1 by default. `--depth` bounds how deeply rules nest, 8 by default. `--seed` makes the output reproducible. See [Agent tooling](/docs/agent-tooling).

## semver

```sh
langue semver <old> <new> [--count <count>] [--seed <seed>] [--fail-on <bump>]
```

Compares two versions of a grammar and prints the version bump the change needs: `major` if the new grammar rejects a program the old one accepts, or parses a program into a different syntax tree, `minor` if it only accepts new programs, and `patch` otherwise. Before the bump, it prints a small example of each kind of difference it found, labelled `removed`, `added` or `changed`.

Differences are found by sampling `--count` random programs from each grammar, 100 by default, so a `patch` result means no difference was found, not that there is none. `--seed` changes which programs are sampled. Each example is shrunk with the same steps as `reduce`. A changed syntax tree counts as breaking because the [typed syntax tree API](/docs/rust-api) and editor queries depend on node kinds.

With `--fail-on major`, the command fails after printing a `major` bump, and with `--fail-on minor`, after printing a `major` or `minor` bump, which is useful in continuous integration.

## package

```sh
langue package <editor> <grammar> [--output <directory>]
```

Packages an editor extension for a grammar. The editor is `helix`, `neovim`, `vscode`, `vscode-wasm` or `zed`. Without `--output`, the extension is written to a directory named after the editor and the grammar file, like `vscode-calc`. See [Packaging](/docs/packaging).

## test

```sh
langue test [--bless] <grammar> <fixtures>...
```

Runs test fixtures against a grammar. With `--bless`, rewrites the fixtures' expected sections with actual output. See [Testing](/docs/testing).

## serve

```sh
langue serve [grammar]
```

Runs a language server for a grammar over standard input and output. Without a grammar, it serves langue grammars themselves. See [Editors](/docs/editors).

## mcp

```sh
langue mcp <grammar>
```

Runs a [Model Context Protocol](https://modelcontextprotocol.io) server for a grammar over standard input and output, so coding agents can check, parse, format and navigate files in the language. See [Agent tooling](/docs/agent-tooling).
