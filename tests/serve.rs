use super::*;

#[test]
fn serve_invalid_grammar() {
  Test::new()
    .write(
      "foo.langue",
      indoc! {"
      grammar foo;
      Bar = baz;
    "},
    )
    .args(["serve", "foo.langue"])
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
