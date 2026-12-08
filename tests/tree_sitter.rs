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
      Backend::TreeSitter
        .generate(
          &fs::read_to_string(format!("examples/{name}.langue")).unwrap()
        )
        .unwrap(),
      vec![
        Artifact {
          contents: fs::read_to_string(format!("tests/tree-sitter/{name}.js"))
            .unwrap(),
          path: "grammar.js".into(),
        },
        Artifact {
          contents: fs::read_to_string(format!("tests/tree-sitter/{name}.scm"))
            .unwrap(),
          path: "queries/highlights.scm".into(),
        },
        Artifact {
          contents: fs::read_to_string(format!(
            "tests/tree-sitter/{name}-locals.scm"
          ))
          .unwrap(),
          path: "queries/locals.scm".into(),
        },
        Artifact {
          contents: fs::read_to_string(format!(
            "tests/tree-sitter/{name}-folds.scm"
          ))
          .unwrap(),
          path: "queries/folds.scm".into(),
        },
        Artifact {
          contents: fs::read_to_string(format!(
            "tests/tree-sitter/{name}-tags.scm"
          ))
          .unwrap(),
          path: "queries/tags.scm".into(),
        },
        Artifact {
          contents: fs::read_to_string(format!(
            "tests/tree-sitter/{name}.json"
          ))
          .unwrap(),
          path: "tree-sitter.json".into(),
        },
      ],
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
