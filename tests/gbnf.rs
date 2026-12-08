use {
  langue::{Artifact, Backend},
  pretty_assertions::assert_eq,
  std::fs,
};

#[test]
fn examples() {
  #[track_caller]
  fn case(name: &str) {
    assert_eq!(
      Backend::Gbnf
        .generate(
          &fs::read_to_string(format!("examples/{name}.langue")).unwrap()
        )
        .unwrap(),
      vec![Artifact {
        contents: fs::read_to_string(format!("tests/gbnf/{name}.gbnf"))
          .unwrap(),
        path: "grammar.gbnf".into(),
      }],
    );
  }

  case("graphql");
  case("json");
  case("langue");
  case("lua");
  case("modules");
  case("sql");
  case("toml");
}
