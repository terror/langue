use super::*;

#[test]
fn parse() {
  Test::new()
    .write(
      "foo.langue",
      indoc! {"
      grammar foo;
      token bar = /[a-z]+/;
      Baz = bar;
    "},
    )
    .write("qux", "qux")
    .args(["parse", "foo.langue", "qux"])
    .stdout(indoc! {r#"
      ROOT@0..3
        Baz@0..3
          bar@0..3 "qux"
    "#})
    .success();
}

#[test]
fn parse_invalid_grammar() {
  Test::new()
    .write(
      "foo.langue",
      indoc! {"
      grammar foo;
      Bar = baz;
    "},
    )
    .args(["parse", "foo.langue"])
    .stderr_snapshot()
    .failure();
}

#[test]
fn parse_syntax_error() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["parse", "foo.langue"])
    .stdin("qux")
    .stdout(indoc! {"
      ROOT@0..3
        Bar@0..0
        ERROR@0..3
          ERROR_TOKEN@0..1 \"q\"
          ERROR_TOKEN@1..2 \"u\"
          ERROR_TOKEN@2..3 \"x\"
      error@0..1: expected `'baz'`, found `q`
    "})
    .stderr_snapshot()
    .failure();
}

#[test]
fn parse_messages() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .write("foo.messages", "> qux\nexpected baz\n")
    .args(["parse", "foo.langue", "--messages", "foo.messages"])
    .stdin("q")
    .stdout(indoc! {"
      ROOT@0..1
        Bar@0..0
        ERROR@0..1
          ERROR_TOKEN@0..1 \"q\"
      error@0..1: expected baz
    "})
    .stderr_snapshot()
    .failure();
}

#[test]
fn parse_json() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["parse", "--format", "json", "foo.langue"])
    .stdin("q")
    .stdout_snapshot()
    .stderr("error: failed to parse `<stdin>`\n")
    .failure();
}

#[test]
fn parse_stdin() {
  Test::new()
    .write(
      "foo.langue",
      indoc! {"
      grammar foo;
      token bar = /[a-z]+/;
      Baz = bar;
    "},
    )
    .args(["parse", "foo.langue"])
    .stdin("qux")
    .stdout(indoc! {r#"
      ROOT@0..3
        Baz@0..3
          bar@0..3 "qux"
    "#})
    .success();
}
