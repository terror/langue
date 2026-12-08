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
      Backend::Textmate
        .generate(
          &fs::read_to_string(format!("examples/{name}.langue")).unwrap()
        )
        .unwrap(),
      vec![Artifact {
        contents: fs::read_to_string(format!(
          "tests/textmate/{name}.tmLanguage.json"
        ))
        .unwrap(),
        path: format!("{name}.tmLanguage.json").into(),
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
