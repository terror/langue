use super::*;

const GRAMMAR: &str = r#"
grammar foo;
kind bar: hoisted @export;
token name = /[a-z]+/;
token path = /"[^"]*"/;
trivia space = /\s+/;
Items = (Import | Def | Use)*;
Import = 'import' path @import;
Def = 'def' name @def(bar);
Use = 'use' name @ref(bar);
"#;

#[test]
fn analyze() {
  Test::new()
    .write("foo.langue", GRAMMAR)
    .write("bar/baz.foo", "import \"../qux.foo\" use a")
    .write("qux.foo", "def a")
    .args(["analyze", "foo.langue", "bar/baz.foo"])
    .success();
}

#[test]
fn analyze_errors() {
  Test::new()
    .write("foo.langue", GRAMMAR)
    .write("bar.foo", "import \"baz.foo\" use a")
    .args(["analyze", "foo.langue", "bar.foo"])
    .stderr_snapshot()
    .failure();
}

#[test]
fn analyze_json() {
  Test::new()
    .write("foo.langue", GRAMMAR)
    .write("bar.foo", "def a")
    .write("baz.foo", "def a")
    .write("qux.foo", "import \"bar.foo\" import \"baz.foo\" use a")
    .args(["analyze", "foo.langue", "qux.foo", "--format", "json"])
    .stdout_snapshot()
    .success();
}

#[test]
fn analyze_labels() {
  Test::new()
    .write("foo.langue", GRAMMAR)
    .write("bar.foo", "def a")
    .write("baz.foo", "def a")
    .write("qux.foo", "import \"bar.foo\" import \"baz.foo\" use a")
    .args(["analyze", "foo.langue", "qux.foo"])
    .stderr_snapshot()
    .success();
}
