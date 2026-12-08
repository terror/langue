use {super::*, pretty_assertions::assert_eq};

fn shape(node: &SyntaxNode) -> String {
  let children = node
    .children_with_tokens()
    .filter_map(|child| match child {
      NodeOrToken::Node(node) => Some(shape(&node)),
      NodeOrToken::Token(token) => {
        (!token.text().trim().is_empty()).then(|| token.text().to_owned())
      }
    })
    .collect::<Vec<String>>();

  match children.as_slice() {
    [child] => child.clone(),
    _ => format!("({})", children.join(" ")),
  }
}

#[test]
fn references() {
  #[track_caller]
  fn case(language: &Language, dir: &Path, valid: bool) {
    let Ok(entries) = fs::read_dir(dir) else {
      return;
    };

    for entry in entries {
      let path = entry.unwrap().path();

      let text = fs::read_to_string(&path).unwrap();

      assert_eq!(
        language.parse(&text).errors.is_empty(),
        valid,
        "{}",
        path.display(),
      );
    }
  }

  for entry in fs::read_dir("evals").unwrap() {
    let task = entry.unwrap().path();

    let source = fs::read_to_string(task.join("reference.langue")).unwrap();

    assert_eq!(langue::check(&source), Vec::<Diagnostic>::new());

    let language = source.parse::<Language>().unwrap();

    case(&language, &task.join("valid"), true);
    case(&language, &task.join("invalid"), false);

    if let Ok(hidden) = fs::read_to_string(task.join("hidden.md")) {
      let markdown = hidden.parse::<Markdown>().unwrap();

      for (case, failures) in markdown.run(Some(&source)) {
        assert_eq!(failures, Vec::new(), "{}: {}", task.display(), case.name);
      }
    }

    let Ok(shapes) = fs::read_dir(task.join("shapes")) else {
      continue;
    };

    for entry in shapes {
      let path = entry.unwrap().path();

      if path
        .extension()
        .is_some_and(|extension| extension == "shape")
      {
        continue;
      }

      let text = fs::read_to_string(&path).unwrap();

      let expected = fs::read_to_string(path.with_extension("shape")).unwrap();

      assert_eq!(
        format!("{}\n", shape(&language.parse(&text).syntax())),
        expected,
        "{}",
        path.display(),
      );
    }
  }
}
