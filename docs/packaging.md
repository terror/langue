`langue package` turns a grammar into an editor extension that highlights files and runs `langue serve`.

## VS Code

```sh
langue package vscode calc.langue
```

This writes an extension to `vscode-calc`, or to the directory given with `--output`:

- `package.json` registers the `calc` language for `.calc` files;
- `syntaxes/calc.tmLanguage.json` is a TextMate grammar;
- `language-configuration.json` lists brackets, comments and auto-closing pairs;
- `extension.js` starts `langue serve` with `calc.langue`, a copy of the grammar.

The extension runs the `langue` on your `PATH`. To build and install it:

```sh
cd vscode-calc
npm install
npx @vscode/vsce package --allow-missing-repository --skip-license
code --install-extension calc-0.0.0.vsix
```

Set `publisher`, `version` and the file extensions in `package.json` before publishing.

## VS Code for the Web

```sh
langue package vscode-wasm calc.langue
```

This writes a universal extension to `vscode-wasm-calc` that works in VS Code, on [vscode.dev](https://vscode.dev) and on github.dev. Instead of starting `langue serve`, `src/extension.js` runs `langue.wasm`, the [WebAssembly build](/docs/editors) of the language server, with [`@vscode/wasm-wasi-lsp`](https://www.npmjs.com/package/@vscode/wasm-wasi-lsp). Packaging downloads `langue.wasm` from the release that matches your `langue`, and bundles the extension into `dist/extension.js`:

```sh
cd vscode-wasm-calc
npm install
npx @vscode/vsce package --allow-missing-repository --skip-license
```

The extension depends on the [WASI](https://marketplace.visualstudio.com/items?itemName=ms-vscode.wasm-wasi-core) extension, which VS Code installs with it.

With `--server foo.wasm`, the extension runs `foo.wasm serve` instead, a WASI build of your own server binary that you copy into the extension directory, and packaging skips the download.

## Publishing

Both VS Code extensions include `.github/workflows/publish.yaml`, a GitHub Actions workflow that packages the extension when a tag is pushed and uploads the `.vsix` as a build artifact. If the repository has a `VSCE_PAT` secret, the workflow also publishes to the [Visual Studio Marketplace](https://marketplace.visualstudio.com/vscode), and if it has an `OVSX_PAT` secret, to [Open VSX](https://open-vsx.org). The workflow expects the extension at the root of its repository.

Before publishing, set `publisher` in `package.json` to your Marketplace publisher, and create an Open VSX namespace with the same name:

```sh
npx ovsx create-namespace <publisher> --pat <token>
```

## Zed

```sh
langue package zed calc.langue
```

This writes an extension to `zed-calc`:

- `extension.toml` registers the grammar and a language server;
- `grammar` is the [Tree-sitter grammar](/docs/tree-sitter-and-lark);
- `languages/calc` holds the language's configuration and highlight queries;
- `src/lib.rs` starts `langue serve` with `calc.langue`, a copy of the grammar.

The extension runs the `langue` on your `PATH`. Zed builds Tree-sitter grammars from a git repository, and `extension.toml` points at the extension's own directory, at the `main` branch. To build and install it:

```sh
cd zed-calc/grammar
tree-sitter generate
cd ..
git init -b main
git add .
git commit -m 'Add extension'
```

Then run `zed: install dev extension` and select `zed-calc`. Before publishing, point `repository` and `rev` in `extension.toml` at a published commit.

## Helix

```sh
langue package helix calc.langue
```

This writes a configuration to `helix-calc`:

- `languages.toml` registers the language, its Tree-sitter grammar, and a language server that runs `langue serve` with `calc.langue`, a copy of the grammar;
- `grammar` is the [Tree-sitter grammar](/docs/tree-sitter-and-lark);
- `runtime/queries/calc` holds highlight and locals queries.

`languages.toml` refers to the grammar by absolute path, so package into the directory you'll keep it in. To install it:

```sh
cd helix-calc/grammar
tree-sitter generate
cd ..
cat languages.toml >> ~/.config/helix/languages.toml
mkdir -p ~/.config/helix/runtime/queries
cp -r runtime/queries/calc ~/.config/helix/runtime/queries
hx --grammar build
```

## Neovim

```sh
langue package neovim calc.langue
```

This writes a plugin to `neovim-calc` for Neovim 0.11 or later:

- `ftdetect/calc.lua` sets the filetype of `.calc` files;
- `lsp/langue-calc.lua` configures a language server that runs `langue serve` with `langue/calc.langue`, a copy of the grammar;
- `plugin/calc.lua` enables the language server and starts Tree-sitter highlighting;
- `grammar` is the [Tree-sitter grammar](/docs/tree-sitter-and-lark), and `queries/calc` holds its highlight, locals and fold queries.

To build the parser:

```sh
cd neovim-calc/grammar
tree-sitter generate
tree-sitter build -o ../parser/calc.so
```

Then add `neovim-calc` to your `runtimepath`, or install it with a plugin manager.

## TextMate grammars

```sh
langue generate textmate calc.langue
```

The TextMate grammar highlights files before the language server starts, and in tools that only read TextMate grammars. It uses the same classes as semantic tokens: word literals are keywords, other literals are operators, and tokens are highlighted by `@highlight`, or as comments when they are trivia with `comment` in their name.

A token that pushes a mode begins a region, which ends at a token that pops it. TextMate grammars match one line at a time, so tokens that only match across a line break, like an indentation token that starts with `\n`, don't highlight.

## Language configuration

```sh
langue generate language-configuration calc.langue
```

Brackets come from `(` and `)`, `[` and `]`, and `{` and `}` literals. Comments come from comment tokens: a regex that starts and ends with literal text, like `/\/\*([^*]|\*[^\/])*\*\//`, is a block comment, and one that only starts with literal text, like `/#[^\n]*/`, is a line comment. String tokens that start and end with the same character, like `/"[^"]*"/`, add that character as an auto-closing pair.
