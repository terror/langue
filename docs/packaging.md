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
