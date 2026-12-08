use {super::*, pretty_assertions::assert_eq};

#[allow(dead_code, unreachable_pub)]
pub(crate) mod graphql {
  include!("backends/rust/graphql/syntax.rs");
  include!("rebuild/graphql.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod ini {
  include!("backends/rust/ini/syntax.rs");
  include!("rebuild/ini.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod json {
  include!("backends/rust/json/syntax.rs");
  include!("rebuild/json.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod just {
  include!("backends/rust/just/syntax.rs");
  include!("rebuild/just.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod grammar {
  include!("backends/rust/langue/syntax.rs");
  include!("rebuild/langue.rs");
}

#[macro_use]
#[allow(dead_code, unreachable_pub)]
pub(crate) mod lua {
  include!("backends/rust/lua/syntax.rs");
  include!("rebuild/lua.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod modules {
  include!("backends/rust/modules/syntax.rs");
  include!("rebuild/modules.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod python {
  include!("backends/rust/python/syntax.rs");
  include!("rebuild/python.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod queries {
  include!("backends/rust/queries/syntax.rs");
  include!("rebuild/queries.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod sql {
  include!("backends/rust/sql/syntax.rs");
  include!("rebuild/sql.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod struk {
  include!("backends/rust/struk/syntax.rs");
  include!("rebuild/struk.rs");
}

#[allow(dead_code, unreachable_pub)]
pub(crate) mod toml {
  include!("backends/rust/toml/syntax.rs");
  include!("rebuild/toml.rs");
}

#[test]
fn accessors() {
  let language = include_str!("../examples/lua.langue")
    .parse::<Language>()
    .unwrap();

  let binary = language
    .parse("x = 1 + 2")
    .syntax()
    .descendants()
    .find_map(lua::Binary::cast)
    .unwrap();

  assert_eq!(binary.op().unwrap().text(), "+");
  assert_eq!(binary.rhs().unwrap().syntax().to_string(), "2");

  let names = language
    .parse("local foo, bar")
    .syntax()
    .descendants()
    .find_map(lua::NameList::cast)
    .unwrap()
    .names()
    .map(|name| name.text().to_string())
    .collect::<Vec<String>>();

  assert_eq!(names, ["foo", "bar"]);
}

#[test]
fn quote() {
  use lua::{Binary, Expr};

  let sum = expr!("x + 1");

  assert_eq!(
    binary!("$a   *   2", a = sum).syntax().to_string(),
    "(x + 1) * 2",
  );
}

#[test]
fn builder() {
  use lua::{Call, ExprList, Name};

  let args = ExprList::build()
    .exprs([Name::new("a").unwrap(), Name::new("b").unwrap()])
    .finish()
    .unwrap();

  assert_eq!(
    Call::build(Name::new("print").unwrap())
      .args(args)
      .finish()
      .unwrap()
      .syntax()
      .to_string(),
    "print(a, b)",
  );
}

#[test]
fn constructor() {
  use lua::Binary;

  let root = lua::language().parse("x = 1 + 2").syntax();

  let sum = root.descendants().find_map(Binary::cast).unwrap();

  let mut editor = SyntaxEditor::new(root);

  editor.replace(sum.clone(), Binary::new(sum.clone(), "*", sum).unwrap());

  assert_eq!(
    editor.finish(lua::language()),
    Some(vec![Edit {
      range: 4..9,
      text: "(1 + 2) * (1 + 2)".into(),
    }]),
  );
}

#[test]
fn syntax_editor() {
  use lua::Binary;

  let root = lua::language().parse("x = 1 + 2").syntax();

  let sum = root.descendants().find_map(Binary::cast).unwrap();

  let mut editor = SyntaxEditor::new(root);

  editor.replace(sum.syntax().clone(), binary!("$a * 2", a = sum));

  assert_eq!(
    editor.finish(lua::language()),
    Some(vec![Edit {
      range: 4..9,
      text: "(1 + 2) * 2".into(),
    }]),
  );
}

#[test]
fn current() {
  for example in EXAMPLES {
    for artifact in Backend::Rust.generate(example.grammar(), None).unwrap() {
      assert_file(
        &format!(
          "tests/backends/rust/{}/{}",
          example.name,
          artifact.path.display(),
        ),
        &artifact.contents,
      );
    }
  }
}

#[test]
fn cast() {
  let language = include_str!("../examples/json.langue")
    .parse::<Language>()
    .unwrap();

  let node = language.parse("[]").syntax().first_child().unwrap();

  assert_eq!(
    json::Value::cast(node.clone()),
    Some(json::Value::Array(json::Array::cast(node).unwrap())),
  );
}

#[test]
fn checks() {
  let language = include_str!("../examples/json.langue")
    .parse::<Language>()
    .unwrap();

  let parse = language.parse("[1]");

  let mut diagnostics = Vec::new();

  Checks::new()
    .on::<json::Array>(|array, context| {
      context.push(Diagnostic::new("foo", array.syntax().text_range().into()));
    })
    .on::<json::Value>(|value, context| {
      context.push(Diagnostic::new("bar", value.syntax().text_range().into()));
    })
    .validate(&Semantics::new(&language, &parse), &mut diagnostics);

  assert_eq!(
    diagnostics,
    vec![
      Diagnostic::new("foo", 0..3),
      Diagnostic::new("bar", 0..3),
      Diagnostic::new("bar", 1..2),
    ],
  );
}

#[test]
fn checks_semantics() {
  let language = include_str!("../examples/modules.langue")
    .parse::<Language>()
    .unwrap();

  let parse = language.parse("fn foo(bar) = bar; let baz = foo(1, 2);");

  let mut diagnostics = Vec::new();

  Checks::new()
    .on::<modules::Call>(|call, context| {
      let Some(modules::Expr::Name(callee)) = call.callee() else {
        return;
      };

      let Some(name) = callee.name() else {
        return;
      };

      let Some(Resolution::Definition(definition)) = context.resolve(&name)
      else {
        return;
      };

      let Some(function) = definition.cast::<modules::Function>() else {
        return;
      };

      let expected =
        function.params().map_or(0, |params| params.names().count());

      let actual = call.args().map_or(0, |args| args.exprs().count());

      if expected != actual {
        context.push(
          Diagnostic::new(
            format!("expected {expected} arguments, found {actual}"),
            call.syntax().text_range().into(),
          )
          .label("defined here", definition.range()),
        );
      }
    })
    .validate(&Semantics::new(&language, &parse), &mut diagnostics);

  assert_eq!(
    diagnostics,
    vec![
      Diagnostic::new("expected 1 arguments, found 2", 29..38)
        .label("defined here", 3..6),
    ],
  );
}

#[test]
fn pointer() {
  let language = include_str!("../examples/json.langue")
    .parse::<Language>()
    .unwrap();

  let array = language
    .parse("[1]")
    .syntax()
    .descendants()
    .find_map(json::Array::cast)
    .unwrap();

  let pointer = AstPtr::new(&array);

  assert_eq!(
    pointer
      .to_node(&language.parse("[1]").syntax())
      .map(|array| array.syntax().to_string()),
    Some("[1]".into()),
  );
  assert_eq!(pointer.to_node(&language.parse("{}").syntax()), None);
}

#[test]
fn parse_as() {
  #[track_caller]
  fn case<N: AstNode>(text: &str, expected: Option<&str>) {
    let language = include_str!("../examples/json.langue")
      .parse::<Language>()
      .unwrap();

    assert_eq!(
      language
        .parse_as::<N>(text)
        .map(|node| node.syntax().to_string()),
      expected.map(str::to_owned),
    );
  }

  case::<json::Array>(" [1] ", Some("[1]"));
  case::<json::Member>("\"foo\": 1", Some("\"foo\": 1"));
  case::<json::Value>("null", Some("null"));
  case::<json::Array>("{}", None);
  case::<json::Member>("\"foo\": 1,", None);
}
