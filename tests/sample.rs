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

#[test]
fn sample_cover() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz' | 'qux';")
    .args(["sample", "foo.langue", "--cover", "--seed", "0"])
    .stdout("qux\nbaz\n")
    .success();
}

#[test]
fn sample_scoped() {
  let language = indoc! {"
    grammar foo;
    kind bar: sequential;
    kind baz: hoisted;
    token name = /[a-z]{4}/;
    trivia space = /\\s+/;
    Items = Module Qux Item*;
    Item = Qux | Use | Block | Module | Access;
    Qux = 'let' name @def(bar);
    Use = 'use' name @ref(bar);
    Block @scope = '{' Items '}';
    Module @scope = 'mod' name @def(baz, members) '{' 'fn' name @def(baz) Module* '}';
    Access = 'get' name @ref(baz) '.' name @ref(baz, member);
  "}
  .parse::<Language>()
  .unwrap();

  for sample in Sampler::new(&language, 0, 6).samples(100) {
    assert_eq!(
      Analysis::new(&language, &sample)
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .map(|diagnostic| diagnostic.message.as_str())
        .collect::<Vec<&str>>(),
      Vec::<&str>::new(),
      "{sample}",
    );
  }
}
