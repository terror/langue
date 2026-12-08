use {super::*, pretty_assertions::assert_eq};

fn scaffold() -> TempDir {
  let tempdir = TempDir::new().unwrap();

  let output = Command::new(env!("CARGO_BIN_EXE_langue"))
    .args(["new", "foo"])
    .current_dir(tempdir.path())
    .output()
    .unwrap();

  assert!(
    output.status.success(),
    "{}",
    str::from_utf8(&output.stderr).unwrap(),
  );

  assert_eq!(str::from_utf8(&output.stdout).unwrap(), "");

  assert_eq!(
    str::from_utf8(&output.stderr).unwrap(),
    indoc! {"
      Created `foo`.

      Next steps:
        cd foo
        cargo test
        langue test foo.langue tests/foo.md
        langue package vscode foo.langue
    "},
  );

  tempdir
}

#[test]
fn new() {
  let tempdir = scaffold();

  let root = tempdir.path().join("foo");

  assert_eq!(
    files(&root, &root),
    [
      ".github/workflows/ci.yaml",
      ".gitignore",
      "Cargo.toml",
      "build.rs",
      "example.foo",
      "foo.langue",
      "src/lib.rs",
      "src/main.rs",
      "tests/example.rs",
      "tests/foo.md",
      "tests/suite.rs",
    ],
  );

  let grammar = fs::read_to_string(root.join("foo.langue")).unwrap();

  assert_eq!(langue::check(&grammar), Vec::new());

  let language = grammar.parse::<Language>().unwrap();

  let example = fs::read_to_string(root.join("example.foo")).unwrap();

  assert_eq!(Analysis::new(&language, &example).diagnostics, Vec::new());

  assert_eq!(langue::format(&language, &example), Ok(example));

  let markdown = fs::read_to_string(root.join("tests/foo.md"))
    .unwrap()
    .parse::<Markdown>()
    .unwrap();

  for (case, failures) in markdown.run(Some(&grammar)) {
    assert_eq!(failures, Vec::<Failure>::new(), "{}", case.name);
  }
}

#[test]
#[ignore = "builds the generated crate"]
fn new_builds() {
  let tempdir = scaffold();

  let root = tempdir.path().join("foo");

  let manifest = root.join("Cargo.toml");

  fs::write(
    &manifest,
    fs::read_to_string(&manifest).unwrap().replace(
      r#"git = "https://github.com/terror/langue""#,
      &format!("path = {:?}", env!("CARGO_MANIFEST_DIR")),
    ),
  )
  .unwrap();

  let cargo = |arguments: &[&str]| {
    Command::new(env!("CARGO"))
      .args(arguments)
      .current_dir(&root)
      .env("CARGO_TARGET_DIR", tempdir.path().join("target"))
      .output()
      .unwrap()
  };

  let output = cargo(&["test", "--offline"]);

  assert!(
    output.status.success(),
    "{}",
    str::from_utf8(&output.stderr).unwrap(),
  );

  let output = cargo(&["run", "--offline", "--quiet", "--", "example.foo"]);

  assert_eq!(str::from_utf8(&output.stdout).unwrap(), "x\ny\n");

  fs::write(root.join("bad.foo"), "let x = y;\n").unwrap();

  let output = cargo(&["run", "--offline", "--quiet", "--", "bad.foo"]);

  assert_eq!(
    str::from_utf8(&output.stderr).unwrap(),
    "bad.foo:1:9: error: undefined variable `y`\n",
  );
}

#[test]
fn new_existing() {
  Test::new()
    .write("foo", "")
    .args(["new", "foo"])
    .stderr(if cfg!(windows) {
      indoc! {"
        error: failed to create directory `foo`
               └─ Cannot create a file when that file already exists. (os error 183)
      "}
    } else {
      indoc! {"
        error: failed to create directory `foo`
               └─ File exists (os error 17)
      "}
    })
    .failure();
}

#[test]
fn new_invalid_name() {
  Test::new()
    .args(["new", "Foo"])
    .stderr(
      "error: invalid project name `Foo`, names must be lowercase letters, digits and underscores, starting with a letter\n",
    )
    .failure();
}
