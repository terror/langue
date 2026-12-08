`langue serve` runs a language server for a grammar over standard input and output, so any editor with a language server client can use it.

## VS Code

`langue package vscode` generates an extension that starts the server. See [Packaging](/docs/packaging).

## Neovim

```lua
vim.lsp.config('calc', {
  cmd = { 'langue', 'serve', '/path/to/calc.langue' },
  filetypes = { 'calc' },
})

vim.lsp.enable('calc')
```

## Editing grammars

Run `langue serve` without a grammar to get diagnostics, highlighting and navigation while editing `.langue` files.

## Features

The server provides:

- diagnostics for syntax errors and unresolved names;
- semantic tokens from `@highlight` and name resolution;
- hover, go to definition, references, document highlights and rename;
- completion of keywords and visible names;
- document symbols, folding ranges and selection ranges;
- formatting.
