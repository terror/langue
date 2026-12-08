use super::*;

#[test]
fn format() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia baz = /\\s+/; Qux = bar*;",
    )
    .args(["format", "foo.langue"])
    .stdin("a   b")
    .stdout("a b")
    .success();
}

#[test]
fn format_json() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["format", "--format", "json", "foo.langue"])
    .stdin("baz")
    .stdout(indoc! {r#"
      {
        "diagnostics": [],
        "formatted": "baz"
      }
    "#})
    .success();
}

#[test]
fn format_json_invalid() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["format", "--format", "json", "foo.langue"])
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
        "formatted": null
      }
    "#})
    .stderr("error: failed to format `<stdin>`\n")
    .failure();
}

#[test]
fn format_invalid() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["format", "foo.langue"])
    .stdin("qux")
    .stderr(indoc! {"
      error: expected `'baz'`, found `q`
         ╭─[ <stdin>:1:1 ]
         │
       1 │ qux
         │ ┬
         │ ╰── expected `'baz'`, found `q`
      ───╯
      error: failed to format `<stdin>`
    "})
    .failure();
}
