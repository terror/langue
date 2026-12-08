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

Each rule becomes a struct, and each rule with labeled alternatives becomes an enum. Each type implements `langue::AstNode`, which casts syntax nodes to it. Fields become accessors:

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

fn main() -> std::io::Result<()> {
  langue::Server::run(language, Calc)
}
```

The server is behind the default `server` feature. Without it, langue builds for WebAssembly.

## Diagnostics

`Diagnostic::new` creates an error, and `Diagnostic::warning` a warning. Labels point at related code, and fixes are edits the language server offers as quick fixes:

```rust
let diagnostic = langue::Diagnostic::warning("unused import", range.clone())
  .label("first imported here", first)
  .fix(
    "Remove the import",
    vec![langue::Edit {
      range,
      text: String::new(),
    }],
  );
```

`tag` marks a diagnostic with `Tag::Unnecessary` or `Tag::Deprecated`, which editors show faded out or struck through.

`display` formats a diagnostic with the line and column where it starts, as in ``1:9: error: undefined variable `y` ``.

## Checks

`Checks` validates the generated types. `on` registers a check for one type, and the check reports diagnostics through its context:

```rust
let checks = langue::Checks::new().on::<Binary>(|binary, context| {
  let divides = binary.op().is_some_and(|op| op.text() == "/");

  let zero = binary
    .rhs()
    .is_some_and(|rhs| rhs.syntax().to_string() == "0");

  if divides && zero {
    context.push(langue::Diagnostic::warning(
      "division by zero",
      binary.syntax().text_range().into(),
    ));
  }
});

langue::Server::run(language, checks)?;
```

`Checks` implements `Hooks`, so it can be passed to `Server::run` directly, or called from the `validate` method of another `Hooks` implementation.
