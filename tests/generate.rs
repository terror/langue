use super::*;

#[test]
fn generate() {
  Test::new()
    .write("foo.langue", "grammar foo; token bar = /b/; Baz = bar;")
    .args(["generate", "rust", "foo.langue"])
    .stdout(indoc! {"
      pub mod token {
        pub const BAR: ::langue::SyntaxKind = ::langue::SyntaxKind(3);
      }

      #[derive(Clone, Debug, Eq, Hash, PartialEq)]
      pub struct Baz(::langue::SyntaxNode);

      impl Baz {
        pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(4);

        #[must_use]
        pub fn bar(&self) -> Option<::langue::SyntaxToken> {
          self
            .0
            .children_with_tokens()
            .filter_map(::langue::SyntaxElement::into_token)
            .find(|token| matches!(token.kind(), ::langue::SyntaxKind(3)))
        }

        #[must_use]
        pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
          (node.kind() == Self::KIND).then_some(Self(node))
        }

        #[must_use]
        pub fn syntax(&self) -> &::langue::SyntaxNode {
          &self.0
        }
      }

      impl ::langue::AstNode for Baz {
        fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
          Self::cast(node)
        }

        fn syntax(&self) -> &::langue::SyntaxNode {
          self.syntax()
        }
      }
    "})
    .success();
}

#[test]
fn generate_invalid_grammar() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = Baz: 'baz' | 'qux';")
    .args(["generate", "rust", "foo.langue"])
    .stderr(indoc! {"
      error[export]: cannot generate `Bar`: rule mixes labeled and unlabeled alternatives
         ╭─[ foo.langue:1:14 ]
         │
       1 │ grammar foo; Bar = Baz: 'baz' | 'qux';
         │              ─┬─
         │               ╰─── cannot generate `Bar`: rule mixes labeled and unlabeled alternatives
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .failure();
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
