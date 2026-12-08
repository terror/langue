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
    .stderr(indoc! {"
      error: expected `=== <name>`
         ╭─[ qux.test:1:1 ]
         │
       1 │ qux
         │ ─┬─
         │  ╰─── expected `=== <name>`
      ───╯
      error: invalid fixture `qux.test`
    "})
    .failure();
}
