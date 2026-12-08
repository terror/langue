use super::*;

#[derive(Debug, PartialEq)]
enum Expected {
  Snapshot,
  Text(String),
}

impl Expected {
  fn compare(&self, name: &str, actual: &str) -> bool {
    match self {
      Self::Snapshot => false,
      Self::Text(expected) => compare_string(name, actual, expected),
    }
  }

  fn snapshot(&self, name: &str, actual: &str) {
    let Self::Snapshot = self else {
      return;
    };

    let test = thread::current().name().unwrap().replace("::", "__");

    insta::with_settings!(
      {
        omit_expression => true,
        prepend_module_to_snapshot => false,
        snapshot_suffix => name,
      },
      {
        assert_snapshot!(format!("integration__{test}"), actual);
      }
    );
  }
}

pub(crate) struct Test {
  args: Vec<String>,
  expected_files: BTreeMap<String, String>,
  stderr: Expected,
  stdin: String,
  stdout: Expected,
  tempdir: TempDir,
  written: BTreeSet<String>,
}

impl Test {
  pub(crate) fn args<'a>(mut self, args: impl AsRef<[&'a str]>) -> Self {
    assert_eq!(self.args, Vec::<String>::new());
    self.args = args.as_ref().iter().map(|arg| (*arg).to_owned()).collect();
    self
  }

  pub(crate) fn expect_file(
    mut self,
    path: &str,
    contents: impl Into<String>,
  ) -> Self {
    assert!(
      self
        .expected_files
        .insert(path.into(), contents.into())
        .is_none()
    );
    self
  }

  #[track_caller]
  pub(crate) fn failure(self) -> Self {
    self.status(1)
  }

  pub(crate) fn new() -> Self {
    Self::with_tempdir(TempDir::new().unwrap(), BTreeSet::new())
  }

  #[track_caller]
  fn status(self, status: i32) -> Self {
    let mut child = Command::new(env!("CARGO_BIN_EXE_langue"))
      .args(&self.args)
      .current_dir(self.tempdir.path())
      .env_remove("RUST_BACKTRACE")
      .env_remove("RUST_LIB_BACKTRACE")
      .stderr(Stdio::piped())
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .spawn()
      .unwrap();

    child
      .stdin
      .take()
      .unwrap()
      .write_all(self.stdin.as_bytes())
      .unwrap();

    let output = child.wait_with_output().unwrap();

    let stdout = str::from_utf8(&output.stdout).unwrap();

    let stderr = str::from_utf8(&output.stderr).unwrap();

    let expected = self
      .written
      .iter()
      .chain(self.expected_files.keys())
      .cloned()
      .collect::<BTreeSet<String>>();

    let actual = files(self.tempdir.path(), self.tempdir.path())
      .into_iter()
      .collect::<BTreeSet<String>>();

    let contents = self.expected_files.iter().map(|(path, expected)| {
      compare_string(
        path,
        &fs::read_to_string(self.tempdir.path().join(path)).unwrap_or_default(),
        expected,
      )
    });

    let mismatches = [
      compare("status", &output.status.code(), &Some(status)),
      self.stdout.compare("stdout", stdout),
      self.stderr.compare("stderr", stderr),
      compare("files", &actual, &expected),
    ]
    .into_iter()
    .chain(contents)
    .collect::<Vec<bool>>();

    self.stdout.snapshot("stdout", stdout);
    self.stderr.snapshot("stderr", stderr);

    assert!(
      !mismatches.contains(&true),
      "`langue {}` did not match",
      self.args.join(" "),
    );

    Self::with_tempdir(self.tempdir, actual)
  }

  pub(crate) fn stderr(mut self, stderr: impl Into<String>) -> Self {
    assert_eq!(self.stderr, Expected::Text(String::new()));
    self.stderr = Expected::Text(stderr.into());
    self
  }

  pub(crate) fn stderr_snapshot(mut self) -> Self {
    assert_eq!(self.stderr, Expected::Text(String::new()));
    self.stderr = Expected::Snapshot;
    self
  }

  pub(crate) fn stdin(mut self, stdin: impl Into<String>) -> Self {
    assert_eq!(self.stdin, "");
    self.stdin = stdin.into();
    self
  }

  pub(crate) fn stdout(mut self, stdout: impl Into<String>) -> Self {
    assert_eq!(self.stdout, Expected::Text(String::new()));
    self.stdout = Expected::Text(stdout.into());
    self
  }

  pub(crate) fn stdout_snapshot(mut self) -> Self {
    assert_eq!(self.stdout, Expected::Text(String::new()));
    self.stdout = Expected::Snapshot;
    self
  }

  #[track_caller]
  pub(crate) fn success(self) -> Self {
    self.status(0)
  }

  fn with_tempdir(tempdir: TempDir, written: BTreeSet<String>) -> Self {
    Self {
      args: Vec::new(),
      expected_files: BTreeMap::new(),
      stderr: Expected::Text(String::new()),
      stdin: String::new(),
      stdout: Expected::Text(String::new()),
      tempdir,
      written,
    }
  }

  pub(crate) fn write(mut self, path: &str, contents: &str) -> Self {
    assert!(self.written.insert(path.into()));
    let path = self.tempdir.path().join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
    self
  }
}

fn compare<T: Debug + PartialEq>(name: &str, actual: &T, expected: &T) -> bool {
  if actual == expected {
    return false;
  }

  eprintln!("{name} mismatch:\n{}", Comparison::new(actual, expected));

  true
}

fn compare_string(name: &str, actual: &str, expected: &str) -> bool {
  if actual == expected {
    return false;
  }

  eprintln!("{name} mismatch:\n{}", StrComparison::new(actual, expected));

  true
}
