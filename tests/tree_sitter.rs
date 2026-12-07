use {
  langue::{TreeSitter, tree_sitter},
  pretty_assertions::assert_eq,
  std::fs,
};

#[test]
fn examples() {
  #[track_caller]
  fn case(name: &str) {
    assert_eq!(
      tree_sitter(
        &fs::read_to_string(format!("examples/{name}.langue")).unwrap()
      )
      .unwrap(),
      TreeSitter {
        grammar: fs::read_to_string(format!("tests/tree-sitter/{name}.js"))
          .unwrap(),
        highlights: fs::read_to_string(format!("tests/tree-sitter/{name}.scm"))
          .unwrap(),
      },
    );
  }

  case("graphql");
  case("json");
  case("just");
  case("langue");
  case("lua");
}
