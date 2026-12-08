use super::*;

struct Subject {
  grammar: String,
  texts: Vec<String>,
}

fn injections(language: &Language, text: &str) -> Vec<(String, Range<usize>)> {
  let mut injections = language
    .injections(&language.parse(text))
    .into_iter()
    .filter(|injection| !injection.range.is_empty())
    .map(|injection| (injection.language, injection.range))
    .collect::<Vec<(String, Range<usize>)>>();

  injections.sort_by_key(|(_, range)| (range.start, range.end));

  injections
}

fn offset(text: &str, row: usize, column: usize) -> usize {
  text
    .split_inclusive('\n')
    .take(row)
    .map(str::len)
    .sum::<usize>()
    + column
}

fn point(point: &str) -> (usize, usize) {
  let (row, column) = point
    .trim_start_matches('(')
    .trim_end_matches(')')
    .split_once(", ")
    .unwrap();

  (row.parse().unwrap(), column.parse().unwrap())
}

fn subjects() -> Vec<Subject> {
  let queries = format!(
    "{}\nlanguage sql = 'sql.langue';\n",
    fs::read_to_string("examples/queries.langue").unwrap(),
  );

  let language = queries.parse::<Language>().unwrap();

  let mut texts = Sampler::new(&language, 0, 8).samples(50);

  texts.push(fs::read_to_string("examples/queries.q").unwrap());

  let mut subjects = vec![Subject {
    grammar: queries,
    texts,
  }];

  let tokens = indoc! {r"
    grammar foo;
    token code = /<[^>]*>/ @inject(bar);
    token name = /[a-z]+/;
    trivia space = /\s+/;
    Items = (code | name)*;
  "};

  subjects.push(Subject {
    grammar: tokens.into(),
    texts: Sampler::new(&tokens.parse::<Language>().unwrap(), 0, 8).samples(50),
  });

  subjects
}

#[test]
#[ignore = "runs the tree-sitter CLI"]
fn tree_sitter() {
  for subject in subjects() {
    let language = subject.grammar.parse::<Language>().unwrap();

    let tempdir = TempDir::new().unwrap();

    let artifacts = Backend::TreeSitter
      .generate(&subject.grammar, None)
      .unwrap();

    for artifact in &artifacts {
      let path = tempdir.path().join(&artifact.path);
      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(path, &artifact.contents).unwrap();
    }

    let output = Command::new("tree-sitter")
      .arg("generate")
      .current_dir(tempdir.path())
      .output()
      .unwrap();

    assert!(
      output.status.success(),
      "{}",
      String::from_utf8(output.stderr).unwrap()
    );

    let query =
      fs::read_to_string(tempdir.path().join("queries/injections.scm"))
        .unwrap();

    let languages = query
      .split("\n((")
      .map(|pattern| {
        let (_, language) =
          pattern.split_once("injection.language \"").unwrap();
        language.split_once('"').unwrap().0.to_owned()
      })
      .collect::<Vec<String>>();

    for (i, text) in subject.texts.iter().enumerate() {
      let input = tempdir.path().join(format!("input{i}"));

      fs::write(&input, text).unwrap();

      let output = Command::new("tree-sitter")
        .args(["query", "queries/injections.scm"])
        .arg(&input)
        .current_dir(tempdir.path())
        .output()
        .unwrap();

      assert!(output.status.success());

      let stdout = String::from_utf8(output.stdout).unwrap();

      let mut actual = Vec::new();

      let mut pattern = 0;

      for line in stdout.lines() {
        let line = line.trim();

        if let Some(index) = line.strip_prefix("pattern: ") {
          pattern = index.parse::<usize>().unwrap();
          continue;
        }

        if !line.contains("injection.content") {
          continue;
        }

        let (_, rest) = line.split_once("start: ").unwrap();
        let (start, rest) = rest.split_once(", end: ").unwrap();
        let end = rest.split_once(')').unwrap().0;

        let (row, column) = point(start);
        let start = offset(text, row, column);
        let (row, column) = point(&format!("{end})"));
        let end = offset(text, row, column);

        actual.push((languages[pattern].clone(), start..end));
      }

      actual.sort_by_key(|(_, range)| (range.start, range.end));

      assert_eq!(actual, injections(&language, text), "{text:?}");
    }
  }
}
