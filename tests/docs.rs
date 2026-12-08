use {super::*, pretty_assertions::assert_eq};

#[test]
fn grammars() {
  for entry in fs::read_dir("docs").unwrap() {
    let path = entry.unwrap().path();

    let markdown = fs::read_to_string(&path).unwrap();

    for block in markdown.split("```langue\n").skip(1) {
      let (grammar, _) = block.split_once("```").unwrap();

      if grammar.starts_with("grammar ") {
        assert_eq!(langue::check(grammar), Vec::new(), "{}", path.display());
      }
    }
  }
}
