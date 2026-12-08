use super::*;

#[test]
fn reduce() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia space = / +/; Baz = bar*;",
    )
    .write("input", "foo bar baz")
    .args(["reduce", "foo.langue", "input", "--", "grep", "-q", "bar"])
    .stdout("bar")
    .success();
}

#[test]
fn reduce_uninteresting() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .write("input", "baz")
    .args(["reduce", "foo.langue", "input", "--", "grep", "-q", "qux"])
    .stderr("error: `input` is not interesting\n")
    .failure();
}
