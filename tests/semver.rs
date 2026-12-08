use super::*;

#[test]
fn semver() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = ('a' | 'b')*;")
    .write("bar.langue", "grammar foo; Bar = ('a' | 'c')*;")
    .args(["semver", "foo.langue", "bar.langue"])
    .stdout("removed: b\nadded: c\nmajor\n")
    .success();
}
