use super::*;

pub(crate) struct VscodeExtension;

impl VscodeExtension {
  pub(crate) fn assets(
    compilation: &Compilation,
  ) -> CompileResult<Vec<Artifact>> {
    let syntaxes = TextmateGrammar::artifacts(compilation)?
      .into_iter()
      .chain(
        TextmateGrammar::embedded(compilation)
          .into_iter()
          .map(|(_, artifact)| artifact),
      )
      .map(|artifact| artifact.nest("syntaxes"));

    Ok(
      compilation
        .sources("")
        .into_iter()
        .chain(LanguageConfiguration::artifacts(compilation))
        .chain(syntaxes)
        .collect(),
    )
  }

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

  pub(crate) fn contributes(compilation: &Compilation) -> Value {
    let name = compilation.name();

    json!({
      "configurationDefaults": {
        format!("[{name}]"): {
          "editor.insertSpaces": true,
          "editor.tabSize": compilation.language.indent,
        },
      },
      "grammars": iter::once(json!({
        "language": name,
        "path": format!("./syntaxes/{name}.tmLanguage.json"),
        "scopeName": format!("source.{name}"),
      }))
      .chain(TextmateGrammar::embedded(compilation).into_iter().map(
        |(embedded, _)| {
          json!({
            "path": format!("./syntaxes/{embedded}.tmLanguage.json"),
            "scopeName": format!("source.{embedded}"),
          })
        },
      ))
      .collect::<Vec<Value>>(),
      "languages": [{
        "configuration": "./language-configuration.json",
        "extensions": [format!(".{name}")],
        "id": name,
      }],
    })
  }

  fn manifest(compilation: &Compilation) -> Value {
    let name = compilation.name();

    json!({
      "activationEvents": [format!("onLanguage:{name}")],
      "contributes": Self::contributes(compilation),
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
    Ok(
      [
        Artifact::new("extension.js", Self::client(compilation.name(), server)),
        Artifact::json("package.json", &Self::manifest(compilation)),
        Self::workflow(),
      ]
      .into_iter()
      .chain(Self::assets(compilation)?)
      .collect(),
    )
  }

  pub(crate) fn workflow() -> Artifact {
    Artifact::new(
      ".github/workflows/publish.yaml",
      indoc! {"
        name: Publish

        on:
          push:
            tags:
            - '*'

        jobs:
          publish:
            runs-on: ubuntu-latest

            env:
              OVSX_PAT: ${{ secrets.OVSX_PAT }}
              VSCE_PAT: ${{ secrets.VSCE_PAT }}

            steps:
            - name: Checkout
              uses: actions/checkout@v7

            - name: Setup Node
              uses: actions/setup-node@v7
              with:
                node-version: 24

            - name: Install dependencies
              run: npm install

            - name: Package
              run: npx @vscode/vsce package --allow-missing-repository --skip-license --out extension.vsix

            - name: Upload
              uses: actions/upload-artifact@v7
              with:
                name: extension
                path: extension.vsix

            - name: Publish to Visual Studio Marketplace
              if: env.VSCE_PAT != ''
              run: npx @vscode/vsce publish --packagePath extension.vsix

            - name: Publish to Open VSX
              if: env.OVSX_PAT != ''
              run: npx ovsx publish extension.vsix
      "},
    )
  }
}
