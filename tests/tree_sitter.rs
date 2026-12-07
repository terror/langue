use {langue::tree_sitter, pretty_assertions::assert_eq, std::fs};

#[test]
fn examples() {
  #[track_caller]
  fn case(name: &str) {
    assert_eq!(
      tree_sitter(
        &fs::read_to_string(format!("examples/{name}.langue")).unwrap()
      )
      .unwrap(),
      fs::read_to_string(format!("tests/tree-sitter/{name}.js")).unwrap(),
    );
  }

  case("graphql");
  case("json");
  case("just");
  case("langue");
  case("lua");
}
