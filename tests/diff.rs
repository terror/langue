use super::*;

#[test]
fn diff() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = /\\s+/; Baz = Qux*; Qux = 'let' bar ';';",
    )
    .write("old", "let a;\nlet b;")
    .write("new", "let  a;\nlet c;\nlet d;")
    .args(["diff", "foo.langue", "old", "new"])
    .stdout(indoc! {"
      ~ old:2:5 bar `b` -> new:2:5 `c`
      + new:3:1 Qux `let d;`
    "})
    .success();
}

#[test]
fn diff_json() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = /\\s+/; Baz = Qux*; Qux = 'let' bar ';';",
    )
    .write("old", "let a;")
    .write("new", "let b;")
    .args(["diff", "foo.langue", "old", "new", "--format", "json"])
    .stdout(indoc! {r#"
      {
        "changes": [
          {
            "kind": "bar",
            "new": {
              "range": {
                "end": {
                  "column": 6,
                  "line": 1,
                  "offset": 5
                },
                "start": {
                  "column": 5,
                  "line": 1,
                  "offset": 4
                }
              },
              "text": "b"
            },
            "old": {
              "range": {
                "end": {
                  "column": 6,
                  "line": 1,
                  "offset": 5
                },
                "start": {
                  "column": 5,
                  "line": 1,
                  "offset": 4
                }
              },
              "text": "a"
            }
          }
        ]
      }
    "#})
    .success();
}
