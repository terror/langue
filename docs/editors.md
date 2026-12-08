`langue serve` runs a language server for a grammar over standard input and output, so any editor with a language server client can use it.

## VS Code

`langue package vscode` generates an extension that registers the language, highlights it with a TextMate grammar, and starts the server with a copy of the grammar. Package and install the extension again after changing the grammar. See [Packaging](/docs/packaging).

`langue package vscode-wasm` generates the same extension, but runs the WebAssembly build of the server, so it also works on vscode.dev and github.dev.

## Zed

`langue package zed` generates an extension that registers the language, highlights it with a Tree-sitter grammar, and starts the server with a copy of the grammar. See [Packaging](/docs/packaging).

## Helix

`langue package helix` generates a `languages.toml` that registers the language, highlights it with a Tree-sitter grammar, and starts the server with a copy of the grammar. See [Packaging](/docs/packaging).

## Neovim

`langue package neovim` generates a plugin that sets the filetype, highlights it with a Tree-sitter grammar, and starts the server with a copy of the grammar. See [Packaging](/docs/packaging). To configure the server by hand:

```lua
vim.lsp.config('calc', {
  cmd = { 'langue', 'serve', '/path/to/calc.langue' },
  filetypes = { 'calc' },
})

vim.lsp.enable('calc')
```

## WebAssembly

Releases include `langue-<version>-wasm32-wasip1.wasm`, a build of the language server that runs in any WASI runtime, like Wasmtime:

```sh
wasmtime run --dir . langue-<version>-wasm32-wasip1.wasm calc.langue
```

It takes the grammar as its only argument, and runs on one thread.

## Editing grammars

Run `langue serve` without a grammar to get diagnostics, highlighting and navigation while editing `.langue` files.

## Features

The server provides:

- diagnostics for syntax errors and unresolved names;
- semantic tokens from `@highlight` and name resolution;
- hover, go to definition, references, document highlights and rename;
- quick fixes for diagnostics that have them, such as removing an unused definition;
- completion of keywords and visible names;
- document symbols, workspace symbols, folding ranges and selection ranges;
- formatting of whole documents and ranges.
