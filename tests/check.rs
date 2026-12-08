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
    .write(
      "foo.langue",
      indoc! {"
      grammar bar;
      Baz = 'qux' 'quux' | 'qux' 'quux';
    "},
    )
    .args(["check", "foo.langue"])
    .stderr_snapshot()
    .failure();
}

#[test]
fn check_import() {
  Test::new()
    .write("foo.langue", "grammar foo; import 'bar.langue'; Baz = qux;")
    .write("bar.langue", "grammar bar;\ntoken qux = quux;")
    .args(["check", "foo.langue"])
    .stderr(indoc! {"
      error[syntax]: expected regex, found `quux`
         ╭─[ bar.langue:2:13 ]
         │
       2 │ token qux = quux;
         │             ──┬─
         │               ╰─── expected regex, found `quux`
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .failure();
}

#[test]
fn check_language() {
  Test::new()
    .write("foo.langue", "grammar foo; language bar = 'bar.langue';")
    .args(["check", "foo.langue"])
    .stderr(indoc::formatdoc! {"
      warning[unresolved_language]: failed to load language `bar` from 'bar.langue': {error}
         ╭─[ foo.langue:1:29 ]
         │
       1 │ grammar foo; language bar = 'bar.langue';
         │                             ──────┬─────
         │                                   ╰─────── failed to load language `bar` from 'bar.langue': {error}
      ───╯
      ",
      error = std::io::Error::from_raw_os_error(2),
    })
    .success();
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
    .stderr_snapshot()
    .failure();
}

#[test]
fn check_json() {
  Test::new()
    .write("foo.langue", "grammar bar;\nBaz = 'qux' | 'qux';\n")
    .args(["check", "--format", "json", "foo.langue"])
    .stdout_snapshot()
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
    .stderr_snapshot()
    .success();
}

#[test]
fn check_messages() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = / +/; Baz = 'let' bar ';';",
    )
    .write("foo.messages", "> let\nexpected a name\n")
    .args(["check", "foo.langue"])
    .stderr_snapshot()
    .success();
}

#[test]
fn check_invalid_messages() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .write("foo.messages", "> baz\nqux\n")
    .args(["check", "foo.langue"])
    .stderr_snapshot()
    .failure();
}

#[test]
fn check_messages_json() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .write("foo.messages", "> baz\nqux\n")
    .args(["check", "--format", "json", "foo.langue"])
    .stdout_snapshot()
    .stderr("error: invalid messages in `foo.messages`\n")
    .failure();
}
