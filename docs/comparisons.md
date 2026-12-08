langue is one of several ways to build a parser or tools for a language. This page compares it with the common alternatives, including when they're the better choice.

## What langue does

langue turns one grammar into a lossless, error-recovering parser, a formatter, a language server with name resolution, typed Rust accessors, and Tree-sitter and Lark grammars. The grammar is interpreted at runtime, so there's no build step between editing a grammar and using it.

langue is young. It's at version 0.0.0, it's installed from Git rather than crates.io, and its APIs may change.

## Langium

[Langium](https://langium.org) is a language workbench written in TypeScript, and the closest project to langue in purpose. It also turns a grammar into a parser and a language server, and runs in Node.js and in the browser.

Langium is the better choice if:

- your tools are written in TypeScript, or you want to customize the language server with TypeScript code;
- you need what langue doesn't have yet, such as a generated VS Code extension, validation with quick fixes, scoping for member access and qualified names, or a type system library;
- you want a mature project with many users.

langue is the better choice if:

- you want a native binary or a Rust library, without Node.js;
- your name binding fits in annotations. In Langium, scoping beyond the default is written in TypeScript;
- you want a formatter without writing one. Langium formatters are written in TypeScript.

## Tree-sitter

[Tree-sitter](https://tree-sitter.github.io) generates fast, incremental parsers in C. Editors such as Neovim, Helix and Zed use it for highlighting, folding and navigation within a file. It's a parser and a query engine, and doesn't resolve names across files or run a language server.

Tree-sitter is the better choice if:

- you want highlighting in editors that use Tree-sitter grammars;
- your grammar is ambiguous, or needs a hand-written scanner for things like indentation;
- you need to reparse large files on every keystroke.

You can also use both. langue exports a Tree-sitter grammar and highlight queries, so Tree-sitter can highlight in the editor while `langue serve` provides diagnostics, navigation and rename. See [Tree-sitter and Lark](/docs/tree-sitter-and-lark).

## pest, LALRPOP and lelwel

These are parser generators for Rust. They generate a parser for your program to call, and stop there:

- [pest](https://pest.rs) generates PEG parsers, and stops at the first syntax error.
- [LALRPOP](https://github.com/lalrpop/lalrpop) generates LR parsers whose actions build your own syntax tree. LR parsers accept grammars that langue's parser can't.
- [lelwel](https://github.com/0x2a-42/lelwel) generates LL(1) parsers that recover from errors and build a concrete syntax tree, much like langue's.

One of these is the better choice if you only need a parser inside a Rust program, want the parser compiled to Rust rather than interpreted, or need an LR grammar.

langue is the better choice if you also want a formatter, a language server or name resolution, or want to change the grammar without rebuilding.

## Writing it by hand

[rust-analyzer](https://rust-analyzer.github.io) has a hand-written parser that builds [rowan](https://docs.rs/rowan) trees, generated typed accessors over those trees, and an incremental analysis engine. langue builds rowan trees too, and its generated Rust API works the same way.

Writing it by hand is the better choice if:

- the language is large or irregular, with context-sensitive syntax, macros or layout rules;
- you need full control over error recovery, error messages and incremental performance;
- the language needs semantics beyond scopes and imports, such as types, traits or method resolution.

It's also much more code.

## When not to use langue

- The grammar is ambiguous or needs more lookahead. langue's parser looks at most two tokens ahead, and `langue check` rejects alternatives it can't tell apart.
- The language is indentation-sensitive, like Python. The lexer can't produce indent and dedent tokens.
- Names need more than lexical scopes and file imports, such as member access (`a.b`), qualified names or types. The `Hooks` trait adds hover text and diagnostics, and nothing else.
- You need a VS Code extension today. langue doesn't generate one, so you would write the client yourself.
- You need a stable API, or a release on crates.io.
- Files are very large and edited constantly. After each edit, langue lexes the whole file again, and reparses it unless the edit stays within one token.
