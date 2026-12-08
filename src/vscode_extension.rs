use super::*;

pub(crate) struct VscodeExtension;

impl VscodeExtension {
  fn client(name: &str) -> String {
    formatdoc! {"
      const {{ LanguageClient }} = require('vscode-languageclient/node');

      let client;

      exports.activate = (context) => {{
        client = new LanguageClient(
          '{name}',
          '{name}',
          {{
            command: 'langue',
            args: ['serve', context.asAbsolutePath('{name}.langue')],
          }},
          {{ documentSelector: [{{ language: '{name}' }}] }},
        );

        return client.start();
      }};

      exports.deactivate = () => client?.stop();
    "}
  }

  fn manifest(name: &str) -> String {
    let manifest = json!({
      "activationEvents": [format!("onLanguage:{name}")],
      "contributes": {
        "grammars": [{
          "language": name,
          "path": format!("./syntaxes/{name}.tmLanguage.json"),
          "scopeName": format!("source.{name}"),
        }],
        "languages": [{
          "configuration": "./language-configuration.json",
          "extensions": [format!(".{name}")],
          "id": name,
        }],
      },
      "dependencies": { "vscode-languageclient": "^9.0.1" },
      "displayName": name,
      "engines": { "vscode": "^1.82.0" },
      "main": "./extension.js",
      "name": Self::package_name(name),
      "publisher": "langue",
      "version": "0.0.0",
    });

    format!("{manifest:#}\n")
  }

  pub(crate) fn package(
    source: &str,
    context: &Context<'_, '_>,
    language: &Language,
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    let name = context.grammar().name.map_or("", |name| name.text);

    let syntaxes =
      TextmateGrammar::emit(context, language)?
        .into_iter()
        .map(|artifact| Artifact {
          path: Path::new("syntaxes").join(artifact.path),
          ..artifact
        });

    Ok(
      [
        Artifact::new("extension.js", Self::client(name)),
        Artifact::new(&format!("{name}.langue"), source),
        Artifact::new("package.json", Self::manifest(name)),
      ]
      .into_iter()
      .chain(LanguageConfiguration::emit(context, language)?)
      .chain(syntaxes)
      .collect(),
    )
  }

  fn package_name(name: &str) -> String {
    let name = name
      .chars()
      .map(|character| {
        if character.is_ascii_alphanumeric() {
          character.to_ascii_lowercase()
        } else {
          '-'
        }
      })
      .collect::<String>();

    let name = name.trim_start_matches('-');

    if name.is_empty() {
      return "language".into();
    }

    name.into()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn package_name() {
    #[track_caller]
    fn case(name: &str, expected: &str) {
      assert_eq!(VscodeExtension::package_name(name), expected);
    }

    case("foo", "foo");
    case("FooBar", "foobar");
    case("foo_bar", "foo-bar");
    case("_foo", "foo");
    case("_", "language");
  }
}
