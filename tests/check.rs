use super::*;

#[test]
fn check() {
  Test::new()
    .write("foo.langue", "grammar bar;")
    .args(["check", "foo.langue"])
    .success();
}

#[test]
fn check_ambiguous_grammar() {
  Test::new()
    .write("foo.langue", indoc! {"
      grammar bar;
      Baz = 'qux' 'quux' | 'qux' 'quux';
    "})
    .args(["check", "foo.langue"])
    .stderr(indoc! {"
      error[ambiguous_alternatives]: ambiguous alternatives: both can begin with `'qux' 'quux'`
         ╭─[ foo.langue:2:22 ]
         │
       2 │ Baz = 'qux' 'quux' | 'qux' 'quux';
         │       ──────┬─────   ──────┬─────
         │             ╰────────────────────── conflicting alternative
         │                            │
         │                            ╰─────── ambiguous alternatives: both can begin with `'qux' 'quux'`
         │
         │ Help: merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .failure();
}

#[test]
fn check_invalid_grammar() {
  Test::new()
    .write(
      "foo.langue",
      indoc! {"
      grammar bar;
      token baz = qux;
    "},
    )
    .args(["check", "foo.langue"])
    .stderr(indoc! {"
      error[syntax]: expected regex, found `qux`
         ╭─[ foo.langue:2:13 ]
         │
       2 │ token baz = qux;
         │             ─┬─
         │              ╰─── expected regex, found `qux`
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .failure();
}

#[test]
fn check_json() {
  Test::new()
    .write("foo.langue", "grammar bar;\nBaz = 'qux' | 'qux';\n")
    .args(["check", "--format", "json", "foo.langue"])
    .stdout(indoc! {r#"
      {
        "diagnostics": [
          {
            "code": "ambiguous_alternatives",
            "fixes": [],
            "help": "merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them",
            "labels": [
              {
                "message": "conflicting alternative",
                "range": {
                  "end": {
                    "column": 12,
                    "line": 2,
                    "offset": 24
                  },
                  "start": {
                    "column": 7,
                    "line": 2,
                    "offset": 19
                  }
                }
              }
            ],
            "message": "ambiguous alternatives: both can begin with `'qux' end of file`",
            "range": {
              "end": {
                "column": 20,
                "line": 2,
                "offset": 32
              },
              "start": {
                "column": 15,
                "line": 2,
                "offset": 27
              }
            },
            "severity": "error"
          }
        ]
      }
    "#})
    .stderr("error: invalid grammar `foo.langue`\n")
    .failure();
}

#[test]
fn check_missing_grammar() {
  Test::new()
    .args(["check", "foo.langue"])
    .stderr(if cfg!(windows) {
      indoc! {"
        error: failed to read grammar `foo.langue`
               └─ The system cannot find the file specified. (os error 2)
      "}
    } else {
      indoc! {"
        error: failed to read grammar `foo.langue`
               └─ No such file or directory (os error 2)
      "}
    })
    .failure();
}

#[test]
fn check_warning() {
  Test::new()
    .write(
      "foo.langue",
      indoc! {"
      grammar bar;
      Baz = 'qux';
      Quux = 'corge';
    "},
    )
    .args(["check", "foo.langue"])
    .stderr(indoc! {"
      warning[unused_rule]: unused rule `Quux`
         ╭─[ foo.langue:3:1 ]
         │
       3 │ Quux = 'corge';
         │ ──┬─
         │   ╰─── unused rule `Quux`
      ───╯
    "})
    .success();
}
