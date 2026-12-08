use super::*;

const GRAMMAR: &str = "grammar foo; token bar = /[a-z]+/; trivia space = /\\s+/; Baz = Qux*; Qux = 'let' bar ';';";

#[test]
fn merge() {
  Test::new()
    .write("foo.langue", GRAMMAR)
    .write("base", "let a;\n")
    .write("ours", "let a;\nlet b;\n")
    .write("theirs", "let a;\nlet c;\n")
    .args([
      "merge",
      "foo.langue",
      "base",
      "ours",
      "theirs",
      "--output",
      "ours",
    ])
    .expect_file("ours", "let a;\nlet b;\nlet c;\n")
    .success();
}

#[test]
fn merge_conflict() {
  Test::new()
    .write("foo.langue", GRAMMAR)
    .write("base", "let a;\n")
    .write("ours", "let b;\n")
    .write("theirs", "let c;\n")
    .args(["merge", "foo.langue", "base", "ours", "theirs"])
    .stdout(indoc! {"
      <<<<<<< ours
      let b;
      =======
      let c;
      >>>>>>> theirs
    "})
    .stderr("error: 1 merge conflict in `ours`\n")
    .failure();
}
