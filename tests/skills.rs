use {super::*, pretty_assertions::assert_eq};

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

#[test]
fn suites() {
  let skill =
    fs::read_to_string("plugins/langue/skills/langue/SKILL.md").unwrap();

  let (_, grammar) = skill.split_once("```langue\n").unwrap();

  let (grammar, _) = grammar.split_once("```").unwrap();

  for path in [
    "plugins/langue/skills/langue/SKILL.md",
    "plugins/langue/skills/langue/references/testing.md",
  ] {
    let markdown = fs::read_to_string(path).unwrap();

    for block in markdown.split("````markdown\n").skip(1) {
      let (suite, _) = block.split_once("````").unwrap();

      let indent = &suite[suite.trim_end_matches(' ').len()..];

      let suite = suite
        .lines()
        .map(|line| line.strip_prefix(indent).unwrap_or(line))
        .collect::<Vec<&str>>()
        .join("\n")
        .parse::<Markdown>()
        .unwrap();

      for (case, failures) in suite.run(Some(grammar)) {
        assert_eq!(failures, Vec::new(), "{path}: {}", case.name);
      }
    }
  }
}
