use super::*;

const FILES: &str = r#"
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

#[test]
fn rewrite_capture() {
  Test::new()
    .write(
      "foo.langue",
      "
        grammar foo;
        kind bar: sequential;
        token name = /[a-z]+/;
        trivia space = / +/;
        Items = Item*;
        Item = Def | Use | Block;
        Def = 'def' name @def(bar);
        Use = 'use' name @ref(bar);
        Block @scope = '{' Item* '}';
      ",
    )
    .write("input", "def a use a")
    .args([
      "rewrite",
      "foo.langue",
      "use $x",
      "{ def a use $x }",
      "input",
    ])
    .stdout("def a { def ax use a }")
    .success();
}

#[test]
fn rewrite_files() {
  Test::new()
    .write("foo.langue", FILES)
    .write("lib/a.foo", "def baz")
    .write("b.foo", "def qux\nuse qux")
    .args([
      "rewrite",
      "foo.langue",
      "use qux",
      "use baz",
      "lib/a.foo",
      "b.foo",
    ])
    .expect_file("b.foo", "import \"lib/a.foo\"\ndef qux\nuse baz")
    .success();
}

#[test]
fn rewrite_files_undefined() {
  Test::new()
    .write("foo.langue", FILES)
    .write("a.foo", "def baz")
    .write("b.foo", "import \"a.foo\"\nuse baz")
    .args([
      "rewrite",
      "foo.langue",
      "def baz",
      "def qux",
      "a.foo",
      "b.foo",
    ])
    .stderr(indoc! {"
      error: rewrite leaves `baz` undefined
         ╭─[ b.foo:2:5 ]
         │
       2 │ use baz
         │     ─┬─
         │      ╰─── rewrite leaves `baz` undefined
      ───╯
      error: rewrite failed in 1 file
    "})
    .failure();
}
