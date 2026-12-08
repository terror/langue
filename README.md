## langue

[![release](https://img.shields.io/github/release/terror/langue.svg?label=release&style=flat&labelColor=1d1d1d&color=424242&logo=github)](https://github.com/terror/langue/releases/latest)
[![crates.io](https://img.shields.io/crates/v/langue.svg?style=flat&labelColor=1d1d1d&color=424242&logo=rust)](https://crates.io/crates/langue)
[![build](https://img.shields.io/github/actions/workflow/status/terror/langue/ci.yaml?branch=master&style=flat&labelColor=1d1d1d&color=424242&logo=GitHub%20Actions&logoColor=white&label=build)](https://github.com/terror/langue/actions/workflows/ci.yaml)
[![codecov](https://img.shields.io/codecov/c/gh/terror/langue?style=flat&labelColor=1d1d1d&color=424242&logo=Codecov&logoColor=white)](https://codecov.io/gh/terror/langue)
[![downloads](https://img.shields.io/github/downloads/terror/langue/total.svg?style=flat&labelColor=1d1d1d&color=424242)](https://github.com/terror/langue/releases)

**langue** is a language workbench that turns grammars into language servers.

[Website](https://terror.github.io/langue/) ·
[Documentation](https://terror.github.io/langue/docs/introduction) ·
[Playground](https://terror.github.io/langue/playground)

From a single grammar file, `langue` gives you a lossless, error-recovering
parser, a formatter, and a language server with name binding declared in the
grammar. It can also generate a typed Rust API over the syntax tree, export
Tree-sitter, TextMate, Lark and GBNF grammars, and package a VS Code extension.

For coding agents, it generates sample programs and runs an MCP server that
checks, parses and navigates code in your language. See
[agent tooling](https://terror.github.io/langue/docs/agent-tooling).

## Installation

The easiest way to install it is by using
[cargo](https://doc.rust-lang.org/cargo/index.html), the Rust package manager:

```bash
cargo install langue
```

See the [installation guide](https://terror.github.io/langue/docs/installation) for other package
managers and pre-built binaries.

## Usage

```bash
langue new <name>                       # create a new grammar project
langue check <grammar>                  # check a grammar for errors
langue parse <grammar> [input]          # parse a file and print its syntax tree
langue format <grammar> [input]         # format a file
langue test <grammar> <fixtures>...     # run grammar test fixtures
langue generate <backend> <grammar>     # generate code for another tool
langue package vscode <grammar>         # package a VS Code extension
langue sample <grammar>                 # print random programs
langue serve [grammar]                  # run a language server for a grammar
langue mcp <grammar>                    # run an MCP server for coding agents
```

See the documentation for
[command-line usage](https://terror.github.io/langue/docs/command-line),
[writing grammars](https://terror.github.io/langue/docs/grammars),
[name resolution](https://terror.github.io/langue/docs/name-resolution),
[editor setup](https://terror.github.io/langue/docs/editors), and
[the Rust API](https://terror.github.io/langue/docs/rust-api).
