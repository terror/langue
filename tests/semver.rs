use super::*;

#[test]
fn semver() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = ('a' | 'b')*;")
    .write("bar.langue", "grammar foo; Bar = ('a' | 'c')*;")
    .args(["semver", "foo.langue", "bar.langue"])
    .stdout(indoc! {"
      removed: b
      added: c
      major
    "})
    .success();
}

#[test]
fn semver_fail_on() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'a'*;")
    .write("bar.langue", "grammar foo; Bar = ('a' | 'b')*;")
    .args(["semver", "--fail-on", "minor", "foo.langue", "bar.langue"])
    .stdout(indoc! {"
      added: b
      minor
    "})
    .stderr("error: `bar.langue` needs a minor version bump\n")
    .failure();
}
