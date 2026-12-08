use {
  langue::{Diagnostic, Language},
  pretty_assertions::assert_eq,
  std::{fs, path::Path},
};

#[test]
fn references() {
  #[track_caller]
  fn case(language: &Language, dir: &Path, valid: bool) {
    for entry in fs::read_dir(dir).unwrap() {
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
  }
}
