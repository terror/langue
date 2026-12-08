use super::*;

#[test]
fn decode() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = / +/; Baz = 'let' bar '=' bar;",
    )
    .args(["decode", "foo.langue", "--token", "=", "--token", "let"])
    .stdin("let a")
    .stdout(indoc! {r#"
      {
        "allowed": [
          "=",
          "let"
        ],
        "complete": false,
        "expected": [
          "'='",
          "bar"
        ],
        "prefix": 5,
        "viable": true
      }
    "#})
    .success();
}

#[test]
fn decode_invalid() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = / +/; Baz = 'let' bar '=' bar;",
    )
    .args(["decode", "foo.langue"])
    .stdin("let = a")
    .stdout(indoc! {r#"
      {
        "allowed": [],
        "complete": false,
        "expected": [
          "bar"
        ],
        "prefix": 4,
        "viable": false
      }
    "#})
    .success();
}
