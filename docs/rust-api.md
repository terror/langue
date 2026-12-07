langue is also a Rust library. It compiles grammars at runtime, runs the language server, and generates typed syntax tree APIs at build time.

## Parsing

```rust
let language = std::fs::read_to_string("calc.langue")?
  .parse::<langue::Language>()
  .map_err(|diagnostics| /* ... */)?;

let parse = language.parse("let x = 1 + 2;");

println!("{}", language.tree(&parse));
```

`Language::analyze` returns the parse along with diagnostics and highlights, and `Language::format` formats a document.

## Typed syntax trees

`langue::build` generates Rust types for a grammar from a build script:

```rust
// build.rs
fn main() -> std::io::Result<()> {
  langue::build("calc.langue")
}
```

The generated code is written to `OUT_DIR` with the grammar's name:

```rust
include!(concat!(env!("OUT_DIR"), "/calc.rs"));
```

Each rule becomes a struct, and each rule with labeled alternatives becomes an enum. Fields become accessors:

```rust
for statement in program.statements() {
  if let Some(Expr::Binary(binary)) = statement.value() {
    // ...
  }
}
```

`langue generate rust` prints the same code.

## Language servers

`Server::run` runs a language server for a grammar. Implement `Hooks` to add hover text or extra diagnostics:

```rust
struct Calc;

impl langue::Hooks for Calc {
  fn hover(&self, token: &langue::SyntaxToken) -> Option<String> {
    // ...
  }

  fn validate(
    &self,
    root: &langue::SyntaxNode,
    diagnostics: &mut Vec<langue::Diagnostic>,
  ) {
    // ...
  }
}

#[tokio::main]
async fn main() {
  langue::Server::run(language, Calc).await;
}
```

The server is behind the default `server` feature. Without it, langue builds for WebAssembly.
