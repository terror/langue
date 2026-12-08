use super::*;

#[test]
fn rewrite() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia space = /\s+/; Baz = Qux*; Qux = bar '(' bar? ')';",
    )
    .write("input", "a(b) c(d)")
    .args(["rewrite", "foo.langue", "$f($x)", "$x($f)", "input"])
    .stdout("b(a) d(c)")
    .success();
}

#[test]
fn rewrite_syntax_error() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia space = /\s+/; Baz = Qux*; Qux = bar '(' bar? ')';",
    )
    .write("input", "a(b)")
    .args(["rewrite", "foo.langue", "$f($x)", "$f", "input"])
    .stderr(indoc! {"
      error: expected `'('`, found end of file
         ╭─[ input:1:2 ]
         │
       1 │ a
         │  │
         │  ╰─ expected `'('`, found end of file
      ───╯
      error: rewriting `input` produces syntax errors
    "})
    .failure();
}
