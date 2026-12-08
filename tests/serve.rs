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
    .stderr_snapshot()
    .failure();
}
