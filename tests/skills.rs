use {langue::Diagnostic, pretty_assertions::assert_eq, std::fs};

#[test]
fn grammars() {
  for path in [
    "plugins/langue/skills/langue/SKILL.md",
    "plugins/langue/skills/langue/references/grammar.md",
    "plugins/langue/skills/langue/references/pitfalls.md",
  ] {
    let markdown = fs::read_to_string(path).unwrap();

    for block in markdown.split("```langue\n").skip(1) {
      let (grammar, _) = block.split_once("```").unwrap();

      if grammar.starts_with("grammar ") {
        assert_eq!(langue::check(grammar), Vec::new(), "{path}");
        continue;
      }

      let errors = langue::check(&format!("grammar foo;\n{grammar}"))
        .into_iter()
        .filter(|diagnostic| diagnostic.code.is_none())
        .collect::<Vec<Diagnostic>>();

      assert_eq!(errors, Vec::new(), "{path}: {grammar}");
    }
  }
}
