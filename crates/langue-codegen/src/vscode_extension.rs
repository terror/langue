use super::*;

pub(crate) struct VscodeExtension;

impl VscodeExtension {
  fn client(name: &str, server: Option<&str>) -> String {
    let (command, args) = match server {
      Some(server) => (json!(server).to_string(), "['serve']".into()),
      None => (
        "'langue'".into(),
        format!("['serve', context.asAbsolutePath('{name}.langue')]"),
      ),
    };

    formatdoc! {"
      const {{ LanguageClient }} = require('vscode-languageclient/node');

      let client;

      exports.activate = (context) => {{
        client = new LanguageClient(
          '{name}',
          '{name}',
          {{
            command: {command},
            args: {args},
          }},
          {{ documentSelector: [{{ language: '{name}' }}] }},
        );

        return client.start();
      }};

      exports.deactivate = () => client?.stop();
    "}
  }

  fn manifest(compilation: &Compilation) -> Value {
    let name = compilation.name();

    json!({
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
      "name": compilation.package_name(),
      "publisher": "langue",
      "version": "0.0.0",
    })
  }

  pub(crate) fn package(
    compilation: &Compilation,
    server: Option<&str>,
  ) -> CompileResult<Vec<Artifact>> {
    let name = compilation.name();

    let syntaxes = TextmateGrammar::artifacts(compilation)?
      .into_iter()
      .map(|artifact| artifact.nest("syntaxes"));

    Ok(
      [
        Artifact::new("extension.js", Self::client(name, server)),
        Artifact::new(&format!("{name}.langue"), compilation.source),
        Artifact::json("package.json", &Self::manifest(compilation)),
      ]
      .into_iter()
      .chain(LanguageConfiguration::artifacts(compilation))
      .chain(syntaxes)
      .collect(),
    )
  }
}
