use super::*;

#[test]
fn sample() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["sample", "foo.langue", "--count", "2", "--seed", "0"])
    .stdout("baz\nbaz\n")
    .success();
}

#[test]
fn sample_unsatisfiable() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; token bar = /a+/; Baz = bar bar;",
    )
    .args(["sample", "foo.langue"])
    .stderr("error: failed to generate a valid sample from `foo.langue`\n")
    .failure();
}
