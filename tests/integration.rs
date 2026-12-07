use {
  executable_path::executable_path,
  indoc::indoc,
  pretty_assertions::assert_eq,
  std::{fs, process::Command, str},
  tempfile::TempDir,
};

struct Test {
  arguments: Vec<&'static str>,
  expected_status: i32,
  expected_stderr: &'static str,
  files: Vec<(&'static str, &'static str)>,
}

impl Test {
  fn arguments(self, arguments: &[&'static str]) -> Self {
    Self {
      arguments: arguments.to_vec(),
      ..self
    }
  }

  fn expected_status(self, expected_status: i32) -> Self {
    Self {
      expected_status,
      ..self
    }
  }

  fn expected_stderr(self, expected_stderr: &'static str) -> Self {
    Self {
      expected_stderr,
      ..self
    }
  }

  fn file(mut self, path: &'static str, contents: &'static str) -> Self {
    self.files.push((path, contents));
    self
  }

  fn new() -> Self {
    Self {
      arguments: Vec::new(),
      expected_status: 0,
      expected_stderr: "",
      files: Vec::new(),
    }
  }

  #[track_caller]
  fn run(self) {
    let tempdir = TempDir::new().unwrap();

    for (path, contents) in self.files {
      fs::write(tempdir.path().join(path), contents).unwrap();
    }

    let output = Command::new(executable_path("langue"))
      .current_dir(tempdir.path())
      .env_remove("RUST_BACKTRACE")
      .env_remove("RUST_LIB_BACKTRACE")
      .args(self.arguments)
      .output()
      .unwrap();

    assert_eq!(
      str::from_utf8(&output.stderr).unwrap(),
      self.expected_stderr
    );
    assert_eq!(str::from_utf8(&output.stdout).unwrap(), "");
    assert_eq!(output.status.code(), Some(self.expected_status));
  }
}

#[test]
fn check() {
  Test::new()
    .file("foo.langue", "grammar bar;")
    .arguments(&["check", "foo.langue"])
    .run();
}

#[test]
fn check_ambiguous_grammar() {
  Test::new()
    .file("foo.langue", "grammar bar;\nBaz = 'qux' 'quux' | 'qux' 'quux';")
    .arguments(&["check", "foo.langue"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error: ambiguous alternatives: both can begin with `'qux' 'quux'`
         ╭─[ foo.langue:2:22 ]
         │
       2 │ Baz = 'qux' 'quux' | 'qux' 'quux';
         │       ──────┬─────   ──────┬─────\x20\x20
         │             ╰────────────────────── conflicting alternative
         │                            │\x20\x20\x20\x20\x20\x20\x20
         │                            ╰─────── ambiguous alternatives: both can begin with `'qux' 'quux'`
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .run();
}

#[test]
fn check_invalid_grammar() {
  Test::new()
    .file("foo.langue", "grammar bar;\ntoken baz = qux;")
    .arguments(&["check", "foo.langue"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error: expected regex, found `qux`
         ╭─[ foo.langue:2:13 ]
         │
       2 │ token baz = qux;
         │             ─┬─\x20\x20
         │              ╰─── expected regex, found `qux`
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .run();
}

#[test]
fn check_missing_grammar() {
  Test::new()
    .arguments(&["check", "foo.langue"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error: failed to read grammar `foo.langue`
             └─ No such file or directory (os error 2)
    "})
    .run();
}

#[test]
fn check_warning() {
  Test::new()
    .file("foo.langue", "grammar bar;\nBaz = 'qux';\nQuux = 'corge';")
    .arguments(&["check", "foo.langue"])
    .expected_stderr(indoc! {"
      warning: unused rule `Quux`
         ╭─[ foo.langue:3:1 ]
         │
       3 │ Quux = 'corge';
         │ ──┬─\x20\x20
         │   ╰─── unused rule `Quux`
      ───╯
    "})
    .run();
}
