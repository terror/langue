use super::*;

const BUILD: &str = "esbuild src/extension.js --bundle --outfile=dist/extension.js --format=cjs --platform=browser --external:vscode";

pub(crate) struct VscodeWasmExtension;

impl VscodeWasmExtension {
  fn client(
    name: &str,
    messages: bool,
    languages: &[(String, String)],
    server: Option<&str>,
  ) -> String {
    let (module, args) = match server {
      Some(server) => (json!(server).to_string(), "['serve']".into()),
      None => (
        "'langue.wasm'".into(),
        format!("['/grammar/{name}.langue']"),
      ),
    };

    formatdoc! {"
      const {{ Uri, workspace }} = require('vscode');
      const {{ LanguageClient }} = require('vscode-languageclient/browser');
      const {{ Wasm }} = require('@vscode/wasm-wasi/v1');
      const {{
        createStdioOptions,
        createUriConverters,
        startServer,
      }} = require('@vscode/wasm-wasi-lsp');

      let client;

      exports.activate = async (context) => {{
        const wasm = await Wasm.load();

        const read = (path) =>
          workspace.fs.readFile(Uri.joinPath(context.extensionUri, path));

        const server = async () => {{
          const grammar = await wasm.createMemoryFileSystem();

          grammar.createFile('{name}.langue', await read('{name}.langue'));{messages}{languages}

          const process = await wasm.createProcess(
            '{name}',
            WebAssembly.compile(await read({module})),
            {{
              args: {args},
              mountPoints: [
                {{ kind: 'workspaceFolder' }},
                {{ kind: 'memoryFileSystem', fileSystem: grammar, mountPoint: '/grammar' }},
              ],
              stdio: createStdioOptions(),
            }},
          );

          return startServer(process);
        }};

        client = new LanguageClient('{name}', '{name}', server, {{
          documentSelector: [{{ language: '{name}' }}],
          uriConverters: createUriConverters(),
        }});

        await client.start();
      }};

      exports.deactivate = () => client?.stop();
    ", messages = if messages {
      format!("\n    grammar.createFile('{name}.messages', await read('{name}.messages'));")
    } else {
      String::new()
    }, languages = languages
      .iter()
      .map(|(path, _)| format!("\n    grammar.createFile('{path}', await read('{path}'));"))
      .collect::<Vec<String>>()
      .concat()}
  }

  fn manifest(compilation: &Compilation, server: Option<&str>) -> Value {
    let name = compilation.name();

    let version = env!("CARGO_PKG_VERSION");

    let release = format!(
      "https://github.com/terror/langue/releases/download/{version}/langue-{version}-wasm32-wasip1.wasm"
    );

    let scripts = match server {
      Some(_) => json!({
        "build": BUILD,
        "vscode:prepublish": "npm run build",
      }),
      None => json!({
        "build": BUILD,
        "server": format!("curl --fail --location --output langue.wasm {release}"),
        "vscode:prepublish": "npm run server && npm run build",
      }),
    };

    json!({
      "activationEvents": [format!("onLanguage:{name}")],
      "browser": "./dist/extension.js",
      "contributes": VscodeExtension::contributes(compilation),
      "devDependencies": {
        "@vscode/wasm-wasi": "^1.0.2",
        "@vscode/wasm-wasi-lsp": "0.1.0-pre.9",
        "esbuild": "^0.28.2",
        "vscode-languageclient": "10.0.0-next.21",
      },
      "displayName": name,
      "engines": { "vscode": "^1.100.0" },
      "extensionDependencies": ["ms-vscode.wasm-wasi-core"],
      "name": compilation.package_name(),
      "publisher": "langue",
      "scripts": scripts,
      "version": "0.0.0",
    })
  }

  pub(crate) fn package(
    compilation: &Compilation,
    server: Option<&str>,
  ) -> CompileResult<Vec<Artifact>> {
    Ok(
      [
        Artifact::new(".vscodeignore", "node_modules\nsrc\n"),
        Artifact::json("package.json", &Self::manifest(compilation, server)),
        Artifact::new(
          "src/extension.js",
          Self::client(
            compilation.name(),
            compilation.messages.is_some(),
            compilation.languages,
            server,
          ),
        ),
        VscodeExtension::workflow(),
      ]
      .into_iter()
      .chain(VscodeExtension::assets(compilation)?)
      .collect(),
    )
  }
}
