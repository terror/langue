use {super::*, pretty_assertions::assert_eq};

#[allow(dead_code, unreachable_pub)]
mod graphql {
  include!("generated/graphql.rs");
}

#[allow(dead_code, unreachable_pub)]
mod ini {
  include!("generated/ini.rs");
}

#[allow(dead_code, unreachable_pub)]
mod json {
  include!("generated/json.rs");
}

#[allow(dead_code, unreachable_pub)]
mod just {
  include!("generated/just.rs");
}

#[allow(dead_code, unreachable_pub)]
mod grammar {
  include!("generated/langue.rs");
}

#[allow(dead_code, unreachable_pub)]
mod lua {
  include!("generated/lua.rs");
}

#[allow(dead_code, unreachable_pub)]
mod modules {
  include!("generated/modules.rs");
}

#[allow(dead_code, unreachable_pub)]
mod sql {
  include!("generated/sql.rs");
}

#[allow(dead_code, unreachable_pub)]
mod toml {
  include!("generated/toml.rs");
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

  let mut diagnostics = Vec::new();

  Checks::new()
    .on::<json::Array>(|array, context| {
      context.push(Diagnostic::new("foo", array.syntax().text_range().into()));
    })
    .on::<json::Value>(|value, context| {
      context.push(Diagnostic::new("bar", value.syntax().text_range().into()));
    })
    .validate(&language.parse("[1]").syntax(), &mut diagnostics);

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
fn generated() {
  #[track_caller]
  fn case(name: &str) {
    assert_eq!(
      Backend::Rust
        .generate(
          &fs::read_to_string(format!("examples/{name}.langue")).unwrap()
        )
        .unwrap(),
      vec![Artifact {
        contents: fs::read_to_string(format!("tests/generated/{name}.rs"))
          .unwrap(),
        path: "syntax.rs".into(),
      }],
    );
  }

  case("graphql");
  case("ini");
  case("json");
  case("just");
  case("langue");
  case("lua");
  case("modules");
  case("sql");
  case("toml");
}
