use super::*;

#[test]
fn errors() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = / +/; Baz = 'let' bar ';';",
    )
    .args(["errors", "foo.langue"])
    .stdout(indoc! {"
      # Baz
      >
      expected `'let'`, found end of file

      # Baz
      > let
      expected `bar`, found end of file

      # Baz
      > let a
      expected `';'`, found end of file
    "})
    .success();
}

#[test]
fn errors_messages() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = / +/; Baz = 'let' bar ';';",
    )
    .write("foo.messages", "> let\nexpected a name\n")
    .args(["errors", "foo.langue"])
    .stdout(indoc! {"
      # Baz
      >
      expected `'let'`, found end of file

      # Baz
      > let a
      expected `';'`, found end of file
    "})
    .success();
}

#[test]
fn errors_invalid_messages() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = / +/; Baz = 'let' bar ';';",
    )
    .write("foo.messages", "> let bar;\nbaz\n")
    .args(["errors", "foo.langue"])
    .stderr_snapshot()
    .failure();
}
