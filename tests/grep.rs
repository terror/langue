use super::*;

#[test]
fn grep() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia space = /\s+/; Baz = Qux*; Qux = bar '(' bar? ')';",
    )
    .write(
      "input",
      indoc! {"
        a(b)
        c()
        a(d)
      "},
    )
    .args(["grep", "foo.langue", "a($x)", "input"])
    .stdout(indoc! {"
      input:1:1: a(b)
      input:3:1: a(d)
    "})
    .success();
}

#[test]
fn grep_invalid_pattern() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["grep", "foo.langue", "qux"])
    .stderr(indoc! {"
      error: expected `'baz'`, found `q`
         ╭─[ <pattern>:1:1 ]
         │
       1 │ qux
         │ ┬
         │ ╰── expected `'baz'`, found `q`
      ───╯
      error: invalid pattern `qux`
    "})
    .failure();
}

#[test]
fn grep_json() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; Baz = bar '(' bar ')';",
    )
    .write("input", "a(b)")
    .args(["grep", "--format", "json", "foo.langue", "a($x)", "input"])
    .stdout_snapshot()
    .success();
}

#[test]
fn grep_unmatched() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz'*;")
    .write("input", "")
    .args(["grep", "foo.langue", "baz", "input"])
    .stderr("error: no matches for `baz`\n")
    .failure();
}
