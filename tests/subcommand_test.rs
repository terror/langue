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

#[test]
fn test_coverage() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = Quux | Corge; Quux = bar; Corge = '(' ')';",
    )
    .write("qux.test", "=== qux\nquux\n")
    .args(["test", "--coverage", "foo.langue", "qux.test"])
    .stdout(indoc! {"
      2 of 4 grammar branches covered
      foo.langue:1:69: uncovered alternative in `Qux`: `Corge`
      foo.langue:1:88: uncovered rule in `Corge`: `Corge`
    "})
    .success();
}

#[test]
fn test_coverage_json() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = Quux | Corge | '!'; Quux = bar; Corge = '(' ')';",
    )
    .write("qux.test", "=== qux\nquux\n")
    .write("quux.md", "```foo\n()\n```\n")
    .args([
      "test",
      "--coverage",
      "--format",
      "json",
      "foo.langue",
      "qux.test",
      "quux.md",
    ])
    .stdout_snapshot()
    .success();
}

#[test]
fn test_json() {
  Test::new()
    .write(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .write("qux.test", "=== qux\nquux\n--- format\ncorge\n")
    .args(["test", "--format", "json", "foo.langue", "qux.test"])
    .stdout(indoc! {r#"
      {
        "cases": 1,
        "coverage": null,
        "failed": 1,
        "failures": [
          {
            "actual": "quux\n",
            "case": "qux",
            "diagnostics": null,
            "expected": "corge\n",
            "kind": "format",
            "message": "format output does not match",
            "path": "qux.test"
          }
        ]
      }
    "#})
    .stderr("error: 1 of 1 test cases failed\n")
    .failure();
}

#[test]
fn test_without_grammar() {
  Test::new()
    .write("foo.langue", r"grammar foo; trivia baz = /\s+/; Bar = 'bar';")
    .write(
      "baz.md",
      "---\ngrammar: foo.langue\n---\n```foo\nbar\n```\n",
    )
    .write(
      "qux.md",
      "```langue\ngrammar foo; trivia baz = /\\s+/; Bar = 'bar';\n```\n\n```foo\nbar\n```\n",
    )
    .args(["test", "--format", "json", "baz.md", "qux.md"])
    .stdout(indoc! {r#"
      {
        "cases": 3,
        "coverage": null,
        "failed": 0,
        "failures": []
      }
    "#})
    .success();
}

#[test]
fn test_without_grammar_coverage() {
  Test::new()
    .write("foo.md", "")
    .args(["test", "--coverage", "foo.md"])
    .stderr("error: `--coverage` requires a grammar argument\n")
    .failure();
}

#[test]
fn test_without_grammar_fixture() {
  Test::new()
    .write("foo.test", "")
    .args(["test", "foo.test"])
    .stderr("error: fixture `foo.test` requires a grammar argument\n")
    .failure();
}
