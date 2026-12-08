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
fn reduce_generalize() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /[0-9]+/; Baz = | Qux: '[' (Baz (',' Baz)*)? ']' | Quux: bar;",
    )
    .write("input", "[1,[2,3],4]")
    .args([
      "reduce",
      "--generalize",
      "foo.langue",
      "input",
      "--",
      "grep",
      "-q",
      ",",
    ])
    .stdout("[$a,$b]")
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
