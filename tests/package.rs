use super::*;

#[test]
fn package() {
  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["package", "vscode", "foo.langue"])
    .expect_file(
      "vscode-foo/extension.js",
      indoc! {"
        const { LanguageClient } = require('vscode-languageclient/node');

        let client;

        exports.activate = (context) => {
          client = new LanguageClient(
            'foo',
            'foo',
            {
              command: 'langue',
              args: ['serve', context.asAbsolutePath('foo.langue')],
            },
            { documentSelector: [{ language: 'foo' }] },
          );

          return client.start();
        };

        exports.deactivate = () => client?.stop();
      "},
    )
    .expect_file("vscode-foo/foo.langue", "grammar foo; Bar = 'baz';")
    .expect_file(
      "vscode-foo/language-configuration.json",
      indoc! {r#"
        {
          "autoClosingPairs": [],
          "brackets": [],
          "comments": {},
          "surroundingPairs": []
        }
      "#},
    )
    .expect_file(
      "vscode-foo/package.json",
      indoc! {r#"
        {
          "activationEvents": [
            "onLanguage:foo"
          ],
          "contributes": {
            "grammars": [
              {
                "language": "foo",
                "path": "./syntaxes/foo.tmLanguage.json",
                "scopeName": "source.foo"
              }
            ],
            "languages": [
              {
                "configuration": "./language-configuration.json",
                "extensions": [
                  ".foo"
                ],
                "id": "foo"
              }
            ]
          },
          "dependencies": {
            "vscode-languageclient": "^9.0.1"
          },
          "displayName": "foo",
          "engines": {
            "vscode": "^1.82.0"
          },
          "main": "./extension.js",
          "name": "foo",
          "publisher": "langue",
          "version": "0.0.0"
        }
      "#},
    )
    .expect_file(
      "vscode-foo/syntaxes/foo.tmLanguage.json",
      indoc! {r#"
        {
          "name": "foo",
          "patterns": [
            {
              "match": "\\b(?:baz)\\b",
              "name": "keyword.other.foo"
            }
          ],
          "repository": {},
          "scopeName": "source.foo"
        }
      "#},
    )
    .success();
}
