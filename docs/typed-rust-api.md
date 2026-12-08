This tutorial writes an interpreter for the calculator from [A calculator language](/docs/calculator) in Rust. langue parses the program, and Rust types generated from the grammar let the interpreter walk the syntax tree without matching on node names.

## Setting up

Create a crate and add langue as both a dependency and a build dependency:

```sh
cargo new calc
cd calc
cargo add --git https://github.com/terror/langue langue --no-default-features
cargo add --build --git https://github.com/terror/langue langue --no-default-features
```

The default features include the command line tool and the language server, which the interpreter doesn't need.

Save the finished grammar from the calculator tutorial as `calc.langue` next to `Cargo.toml`.

## Generating types

Add a build script, `build.rs`, next to `Cargo.toml`:

```rust
fn main() -> std::io::Result<()> {
  langue::build("calc.langue")
}
```

`langue::build` writes the generated code to `calc.rs` in `OUT_DIR`, and tells Cargo to run the build script again when the grammar changes. If the grammar has errors, the build fails with their locations:

```text
Error: Custom { kind: InvalidData, error: "calc.langue:16:1: rule `Expr` is left-recursive" }
```

To read the generated code, run `langue generate rust calc.langue`, or open the Rust tab in the [playground](/playground).

## What gets generated

Each rule becomes a type. `Program` has no labels, so it becomes a struct. `Statement` and `Expr` have labeled alternatives, so they become enums with a variant for each label, and each label becomes a struct:

```rust
pub enum Statement {
  Let(Let),
  Print(Print),
}
```

The three `Binary` alternatives share one `Binary` struct.

Fields become methods:

| Element | Method |
| --- | --- |
| `name:name` in `Let` | `fn name(&self) -> Option<SyntaxToken>` |
| `value:Expr` in `Let` | `fn value(&self) -> Option<Expr>` |
| `op:('+' \| '-')` in `Binary` | `fn op(&self) -> Option<SyntaxToken>` |
| `Statement*` in `Program` | `fn statements(&self) -> impl Iterator<Item = Statement>` |

A labeled element gets a method named after its label. An unlabeled rule or token gets a method named after it in snake case. Tokens are returned as `langue::SyntaxToken`, and rules as their generated type. Repeated elements return an iterator, and methods named after a rule or token are pluralized, like `statements`.

Methods return `Option` because the parser recovers from errors, so a node can be missing parts. In `print 1 +;`, the `Binary` node has no right-hand side, and `rhs()` returns `None`.

Every type also has `cast`, which converts a `langue::SyntaxNode` into the type if the node has the right kind, and `syntax`, which returns the underlying node. A `token` module has a constant for each token kind, such as `token::NUMBER`.

## Parsing

Put the generated code in a module in `src/main.rs`:

```rust
#[allow(dead_code)]
mod syntax {
  include!(concat!(env!("OUT_DIR"), "/calc.rs"));
}
```

The generated types identify nodes by number, so they only work with trees parsed by a `Language` compiled from the same grammar. Including the grammar with `include_str!` keeps the two in sync:

```rust
let language = include_str!("../calc.langue")
  .parse::<langue::Language>()
  .expect("invalid grammar");
```

`Language::analyze` parses a program and returns its diagnostics, both syntax errors and undefined or duplicate names. `Language::parse` returns only the syntax errors.

## Evaluating

Here is the whole interpreter:

```rust
use std::{collections::HashMap, env, fs, process};

#[allow(dead_code)]
mod syntax {
  include!(concat!(env!("OUT_DIR"), "/calc.rs"));
}

use syntax::{Expr, Program, Statement};

fn eval(expr: &Expr, variables: &HashMap<String, f64>) -> Option<f64> {
  match expr {
    Expr::Binary(binary) => {
      let lhs = eval(&binary.lhs()?, variables)?;
      let rhs = eval(&binary.rhs()?, variables)?;

      match binary.op()?.text() {
        "+" => Some(lhs + rhs),
        "-" => Some(lhs - rhs),
        "*" => Some(lhs * rhs),
        "/" => Some(lhs / rhs),
        "^" => Some(lhs.powf(rhs)),
        _ => None,
      }
    }
    Expr::Negate(negate) => Some(-eval(&negate.operand()?, variables)?),
    Expr::Number(number) => number.number()?.text().parse().ok(),
    Expr::Paren(paren) => eval(&paren.inner()?, variables),
    Expr::Variable(variable) => variables.get(variable.name()?.text()).copied(),
  }
}

fn run(program: &Program) -> Option<()> {
  let mut variables = HashMap::new();

  for statement in program.statements() {
    match statement {
      Statement::Let(binding) => {
        let value = eval(&binding.value()?, &variables)?;
        variables.insert(binding.name()?.text().to_owned(), value);
      }
      Statement::Print(print) => {
        println!("{}", eval(&print.value()?, &variables)?);
      }
    }
  }

  Some(())
}

fn main() {
  let language = include_str!("../calc.langue")
    .parse::<langue::Language>()
    .expect("invalid grammar");

  let path = env::args().nth(1).expect("usage: calc <file>");

  let text = fs::read_to_string(path).expect("failed to read file");

  let analysis = language.analyze(&text);

  if !analysis.diagnostics.is_empty() {
    for diagnostic in analysis.diagnostics {
      eprintln!("error at {:?}: {}", diagnostic.range, diagnostic.message);
    }

    process::exit(1);
  }

  let program = analysis
    .parse
    .syntax()
    .children()
    .find_map(Program::cast)
    .expect("missing program");

  run(&program).expect("failed to evaluate program");

}
```

The root of the tree is a `ROOT` node, with the `Program` node inside it. The interpreter evaluates only programs without diagnostics, so the accessors it calls all return `Some`.

Given this `input.calc`:

```text
# area of a circle
let r = 2;
let pi = 3.14159;
print pi * r ^ 2;
print -2 ^ 2;
print 2 ^ 3 ^ 2;
```

`cargo run -- input.calc` prints:

```text
12.56636
-4
512
```

And for a program with errors:

```text
let x = x + 1;
print y;
let x = 2;
```

It prints:

```text
error at 8..9: undefined variable `x`
error at 21..22: undefined variable `y`
error at 28..29: duplicate definition of `x`
```

## Walking the tree

`syntax` returns a [rowan](https://docs.rs/rowan) node, so you can navigate the tree in any direction and cast what you find. This collects the name of every variable the program uses:

```rust
let names = program
  .syntax()
  .descendants()
  .filter_map(syntax::Variable::cast)
  .filter_map(|variable| variable.name())
  .map(|name| name.text().to_owned())
  .collect::<Vec<String>>();
```

## Next steps

[Rust API](/docs/rust-api) covers the rest of the library, including running a language server with your own hover text and diagnostics, which needs the default `server` feature.
