use super::*;

#[test]
fn generate() {
  Test::new()
    .write("foo.langue", "grammar foo; token bar = /b/; Baz = bar;")
    .args(["generate", "rust", "foo.langue"])
    .stdout_snapshot()
    .success();
}

#[test]
fn generate_approximation() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; trivia bar = / +/; token baz = /a /; Qux = baz 'qux' @immediate;",
    )
    .args(["generate", "lark", "foo.langue"])
    .stdout_snapshot()
    .stderr_snapshot()
    .success();
}

#[test]
fn generate_invalid_grammar() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = Baz: 'baz' | 'qux';")
    .args(["generate", "rust", "foo.langue"])
    .stderr_snapshot()
    .failure();
}

#[test]
fn generate_messages() {
  Test::new()
    .write("foo.langue", "grammar foo; token bar = /b/; Baz = bar;")
    .write("foo.messages", "> qux\nquux\n")
    .args(["generate", "rust", "foo.langue"])
    .stdout_snapshot()
    .success();
}

#[test]
fn generate_multiple() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["generate", "tree-sitter", "foo.langue"])
    .stderr("error: `tree-sitter` generates multiple files, pass `--output`\n")
    .failure();
}

#[test]
fn generate_output() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["generate", "tree-sitter", "foo.langue", "--output", "qux"])
    .expect_file(
      "qux/grammar.js",
      indoc! {"
        module.exports = grammar({
          name: 'foo',

          extras: $ => [
          ],

          rules: {
            source_file: $ => $.Bar,

            Bar: $ => prec(0, 'baz'),
          },
        });
      "},
    )
    .expect_file("qux/queries/folds.scm", "")
    .expect_file("qux/queries/highlights.scm", "\"baz\" @keyword\n")
    .expect_file("qux/queries/locals.scm", "")
    .expect_file("qux/queries/tags.scm", "")
    .expect_file(
      "qux/tree-sitter.json",
      indoc! {r#"
        {
          "$schema": "https://tree-sitter.github.io/tree-sitter/assets/schemas/config.schema.json",
          "grammars": [
            {
              "name": "foo",
              "scope": "source.foo",
              "file-types": [
                "foo"
              ],
              "injection-regex": "^foo$",
              "highlights": "queries/highlights.scm",
              "locals": "queries/locals.scm",
              "tags": "queries/tags.scm"
            }
          ],
          "metadata": {
            "version": "0.1.0"
          }
        }
      "#},
    )
    .success();
}
