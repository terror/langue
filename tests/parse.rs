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
    .stderr(indoc! {"
      error[undefined_name]: undefined rule or token `baz`
         ╭─[ foo.langue:2:7 ]
         │
       2 │ Bar = baz;
         │       ─┬─
         │        ╰─── undefined rule or token `baz`
         │
         │ Help: define a rule, such as `baz = 'foo';`, or a token, such as `token baz = /foo/;`
      ───╯
      error: invalid grammar `foo.langue`
    "})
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
    .stderr(indoc! {"
      error: expected `'baz'`, found `q`
         ╭─[ <stdin>:1:1 ]
         │
       1 │ qux
         │ ┬
         │ ╰── expected `'baz'`, found `q`
      ───╯
      error: failed to parse `<stdin>`
    "})
    .failure();
}

#[test]
fn parse_json() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["parse", "--format", "json", "foo.langue"])
    .stdin("q")
    .stdout(indoc! {r#"
      {
        "diagnostics": [
          {
            "code": null,
            "fixes": [],
            "help": null,
            "labels": [],
            "message": "expected `'baz'`, found `q`",
            "range": {
              "end": {
                "column": 2,
                "line": 1,
                "offset": 1
              },
              "start": {
                "column": 1,
                "line": 1,
                "offset": 0
              }
            },
            "severity": "error"
          }
        ],
        "tree": {
          "children": [
            {
              "children": [],
              "kind": "Bar",
              "range": {
                "end": 0,
                "start": 0
              }
            },
            {
              "children": [
                {
                  "kind": "ERROR_TOKEN",
                  "range": {
                    "end": 1,
                    "start": 0
                  },
                  "text": "q"
                }
              ],
              "kind": "ERROR",
              "range": {
                "end": 1,
                "start": 0
              }
            }
          ],
          "kind": "ROOT",
          "range": {
            "end": 1,
            "start": 0
          }
        }
      }
    "#})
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
