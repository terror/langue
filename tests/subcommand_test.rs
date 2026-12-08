use super::*;

#[test]
fn test() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .write("qux.test", "=== qux\nquux\n")
    .args(["test", "foo.langue", "qux.test"])
    .success();
}

#[test]
fn test_bless() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .write("qux.test", "=== qux\nquux\n\n--- format\ncorge\n")
    .args(["test", "--bless", "foo.langue", "qux.test"])
    .expect_file("qux.test", "=== qux\nquux\n\n--- format\nquux\n")
    .success();
}

#[test]
fn test_failure() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .write("qux.test", "=== qux\nquux\n--- format\ncorge\n")
    .args(["test", "foo.langue", "qux.test"])
    .stderr(indoc! {"
      error: case `qux` in `qux.test`: format output does not match
      --- expected
      +++ actual
      @@ -1 +1 @@
      -corge
      +quux

      error: 1 of 1 test cases failed
    "})
    .failure();
}

#[test]
fn test_invalid_fixture() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .write("qux.test", "qux\n")
    .args(["test", "foo.langue", "qux.test"])
    .stderr_snapshot()
    .failure();
}

#[test]
fn test_markdown() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .write(
      "baz/qux.langue",
      r"grammar qux; token bar = /[a-z]+/; trivia baz = /\s+/; Quux = bar*;",
    )
    .write(
      "baz/corge.md",
      "---\ngrammar: qux.langue\n---\n# grault\n\n```qux\nA\n```\n",
    )
    .args(["test", "foo.langue", "baz/corge.md"])
    .stderr(indoc! {"
      error: case `grault` in `baz/corge.md`: diagnostics do not match
      --- expected
      +++ actual
      @@ -0,0 +1 @@
      +1:1: error: expected one of `bar`, end of file, found `A`

      error: 1 of 1 test cases failed
    "})
    .failure()
    .args(["test", "--bless", "foo.langue", "baz/corge.md"])
    .expect_file(
      "baz/corge.md",
      indoc! {"
        ---
        grammar: qux.langue
        ---
        # grault

        ```qux
        A
        ```

        ```diagnostics
        1:1: error: expected one of `bar`, end of file, found `A`
        ```
      "},
    )
    .success();
}
