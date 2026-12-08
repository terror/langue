use {super::*, pretty_assertions::assert_eq};

#[track_caller]
fn suites(directory: &str) {
  let mut failures = Vec::new();

  for path in files(Path::new(directory), Path::new(directory)) {
    let path = Path::new(directory).join(path);

    let markdown = fs::read_to_string(&path)
      .unwrap()
      .parse::<Markdown>()
      .unwrap();

    for (case, case_failures) in markdown.run(None) {
      for failure in case_failures {
        failures.push(format!(
          "case `{}` in `{}`: {failure}",
          case.name,
          path.display(),
        ));
      }
    }

    for (case, snapshot) in markdown.snapshots(None) {
      insta::with_settings!(
        {
          omit_expression => true,
          snapshot_path => "snapshots",
          snapshot_suffix => case.name.replace(' ', "_"),
        },
        {
          assert_snapshot!(
            path.file_stem().unwrap().to_str().unwrap(),
            snapshot,
          );
        }
      );
    }
  }

  assert_eq!(failures, Vec::<String>::new());
}

#[test]
fn editor() {
  suites("tests/editor");
}

#[test]
fn lints() {
  suites("tests/lints");
}

#[test]
fn semantics() {
  suites("tests/semantics");
}
