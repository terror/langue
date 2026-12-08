Every command takes a grammar. Commands that read an input file read standard input when the file is left out.

## check

```sh
langue check <grammar>
```

Checks a grammar for errors.

## parse

```sh
langue parse <grammar> [input]
```

Parses a file and prints its syntax tree. Each line shows a node or token, its byte range and, for tokens, its text.

## format

```sh
langue format <grammar> [input]
```

Formats a file and prints the result.

## generate

```sh
langue generate <backend> <grammar> [--output <directory>]
```

Generates code from a grammar. The backend is `rust`, `tree-sitter`, `lark`, `textmate` or `language-configuration`. With `--output`, the generated files are written to that directory. Without it, the single generated file is printed, which works for every backend except `tree-sitter`, which produces several files and needs `--output`.

## package

```sh
langue package <editor> <grammar> [--output <directory>]
```

Packages an editor extension for a grammar. The editor is `vscode`. Without `--output`, the extension is written to a directory named after the editor and the grammar file, like `vscode-calc`. See [Packaging](/docs/packaging).

## serve

```sh
langue serve [grammar]
```

Runs a language server for a grammar over standard input and output. Without a grammar, it serves langue grammars themselves. See [Editors](/docs/editors).
