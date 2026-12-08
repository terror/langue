use {super::*, pretty_assertions::assert_eq};

const WORKFLOW: &str = indoc! {"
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
"};

#[test]
fn package() {
  Test::new()
    .write(
      "foo.langue",
      "grammar foo; language qux = 'qux/qux.langue'; Bar = 'baz';",
    )
    .write("qux/qux.langue", "grammar qux;")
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
    .expect_file("vscode-foo/.github/workflows/publish.yaml", WORKFLOW)
    .expect_file(
      "vscode-foo/foo.langue",
      "grammar foo; language qux = 'foo.qux.langue'; Bar = 'baz';",
    )
    .expect_file("vscode-foo/foo.qux.langue", "grammar qux;")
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
            "configurationDefaults": {
              "[foo]": {
                "editor.insertSpaces": true,
                "editor.tabSize": 2
              }
            },
            "grammars": [
              {
                "language": "foo",
                "path": "./syntaxes/foo.tmLanguage.json",
                "scopeName": "source.foo"
              },
              {
                "path": "./syntaxes/qux.tmLanguage.json",
                "scopeName": "source.qux"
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
    .expect_file(
      "vscode-foo/syntaxes/qux.tmLanguage.json",
      indoc! {r#"
        {
          "name": "qux",
          "patterns": [],
          "repository": {},
          "scopeName": "source.qux"
        }
      "#},
    )
    .success();
}

#[test]
fn package_vscode_wasm() {
  let version = env!("CARGO_PKG_VERSION");

  Test::new()
    .write("foo.langue", "grammar foo; Bar = 'baz';")
    .args(["package", "vscode-wasm", "foo.langue"])
    .expect_file("vscode-wasm-foo/.github/workflows/publish.yaml", WORKFLOW)
    .expect_file("vscode-wasm-foo/.vscodeignore", "node_modules\nsrc\n")
    .expect_file("vscode-wasm-foo/foo.langue", "grammar foo; Bar = 'baz';")
    .expect_file(
      "vscode-wasm-foo/language-configuration.json",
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
      "vscode-wasm-foo/package.json",
      formatdoc! {r#"
        {{
          "activationEvents": [
            "onLanguage:foo"
          ],
          "browser": "./dist/extension.js",
          "contributes": {{
            "configurationDefaults": {{
              "[foo]": {{
                "editor.insertSpaces": true,
                "editor.tabSize": 2
              }}
            }},
            "grammars": [
              {{
                "language": "foo",
                "path": "./syntaxes/foo.tmLanguage.json",
                "scopeName": "source.foo"
              }}
            ],
            "languages": [
              {{
                "configuration": "./language-configuration.json",
                "extensions": [
                  ".foo"
                ],
                "id": "foo"
              }}
            ]
          }},
          "devDependencies": {{
            "@vscode/wasm-wasi": "^1.0.2",
            "@vscode/wasm-wasi-lsp": "0.1.0-pre.9",
            "esbuild": "^0.28.2",
            "vscode-languageclient": "10.0.0-next.21"
          }},
          "displayName": "foo",
          "engines": {{
            "vscode": "^1.100.0"
          }},
          "extensionDependencies": [
            "ms-vscode.wasm-wasi-core"
          ],
          "name": "foo",
          "publisher": "langue",
          "scripts": {{
            "build": "esbuild src/extension.js --bundle --outfile=dist/extension.js --format=cjs --platform=browser --external:vscode",
            "server": "curl --fail --location --output langue.wasm https://github.com/terror/langue/releases/download/{version}/langue-{version}-wasm32-wasip1.wasm",
            "vscode:prepublish": "npm run server && npm run build"
          }},
          "version": "0.0.0"
        }}
      "#},
    )
    .expect_file(
      "vscode-wasm-foo/src/extension.js",
      indoc! {"
        const { Uri, workspace } = require('vscode');
        const { LanguageClient } = require('vscode-languageclient/browser');
        const { Wasm } = require('@vscode/wasm-wasi/v1');
        const {
          createStdioOptions,
          createUriConverters,
          startServer,
        } = require('@vscode/wasm-wasi-lsp');

        let client;

        exports.activate = async (context) => {
          const wasm = await Wasm.load();

          const read = (path) =>
            workspace.fs.readFile(Uri.joinPath(context.extensionUri, path));

          const server = async () => {
            const grammar = await wasm.createMemoryFileSystem();

            grammar.createFile('foo.langue', await read('foo.langue'));

            const process = await wasm.createProcess(
              'foo',
              WebAssembly.compile(await read('langue.wasm')),
              {
                args: ['/grammar/foo.langue'],
                mountPoints: [
                  { kind: 'workspaceFolder' },
                  { kind: 'memoryFileSystem', fileSystem: grammar, mountPoint: '/grammar' },
                ],
                stdio: createStdioOptions(),
              },
            );

            return startServer(process);
          };

          client = new LanguageClient('foo', 'foo', server, {
            documentSelector: [{ language: 'foo' }],
            uriConverters: createUriConverters(),
          });

          await client.start();
        };

        exports.deactivate = () => client?.stop();
      "},
    )
    .expect_file(
      "vscode-wasm-foo/syntaxes/foo.tmLanguage.json",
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

#[track_caller]
fn assert_package(editor: Editor, source: &str, expected: &[(&str, &str)]) {
  let grammar = Backend::TreeSitter
    .generate(source, None)
    .unwrap()
    .into_iter()
    .map(|artifact| Artifact {
      path: Path::new("grammar").join(artifact.path),
      ..artifact
    });

  let mut expected = expected
    .iter()
    .map(|(path, contents)| Artifact {
      contents: (*contents).into(),
      path: path.into(),
    })
    .chain(grammar)
    .collect::<Vec<Artifact>>();

  expected.sort_by(|a, b| a.path.cmp(&b.path));

  let mut actual = editor.package(source, None, &[], "/foo", None).unwrap();

  actual.sort_by(|a, b| a.path.cmp(&b.path));

  assert_eq!(actual, expected);
}

#[test]
fn helix() {
  let source = indoc! {r"
    grammar foo;
    token bar = /[a-z]+/;
    trivia baz = /#[^\n]*/ @highlight(comment);
    Qux = 'let' bar;
  "};

  assert_package(
    Editor::Helix,
    source,
    &[
      ("foo.langue", source),
      (
        "languages.toml",
        indoc! {r##"
          [[language]]
          name = "foo"
          scope = "source.foo"
          file-types = ["foo"]
          comment-tokens = ["#"]
          language-servers = ["langue-foo"]

          [language.indent]
          tab-width = 2
          unit = "  "

          [language-server.langue-foo]
          command = "langue"
          args = ["serve", "/foo/foo.langue"]

          [[grammar]]
          name = "foo"

          [grammar.source]
          path = "/foo/grammar"
        "##},
      ),
      (
        "runtime/queries/foo/highlights.scm",
        indoc! {r#"
          "let" @keyword
          (baz) @comment
        "#},
      ),
      ("runtime/queries/foo/locals.scm", ""),
    ],
  );
}

#[test]
fn indent() {
  let artifacts = Editor::Neovim
    .package(
      "grammar foo; indent 4; Bar = 'baz';",
      None,
      &[],
      "/foo",
      None,
    )
    .unwrap();

  let artifact = artifacts
    .iter()
    .find(|artifact| artifact.path == Path::new("ftplugin/foo.lua"))
    .unwrap();

  assert_eq!(
    artifact.contents,
    indoc! {"
      vim.bo.expandtab = true
      vim.bo.shiftwidth = 4
      vim.bo.softtabstop = 4
    "},
  );
}

#[test]
fn injections() {
  #[track_caller]
  fn case(editor: Editor, path: &str) {
    let artifacts = editor
      .package(
        "grammar foo; token bar = /<[^>]*>/ @inject(baz); Qux = bar;",
        None,
        &[],
        "/foo",
        None,
      )
      .unwrap();

    let artifact = artifacts
      .iter()
      .find(|artifact| artifact.path == Path::new(path))
      .unwrap();

    assert_eq!(
      artifact.contents,
      indoc! {r#"
        ((bar) @injection.content
          (#set! injection.language "baz"))
      "#},
    );
  }

  case(Editor::Helix, "runtime/queries/foo/injections.scm");
  case(Editor::Neovim, "queries/foo/injections.scm");
  case(Editor::Zed, "languages/foo/injections.scm");
}

#[test]
fn languages() {
  #[track_caller]
  fn case(editor: Editor, path: &str, expected: &str) {
    let artifacts = editor
      .package(
        "grammar foo; Bar = 'baz';",
        None,
        &[("foo.bar.langue".into(), "grammar bar;".into())],
        "/foo",
        None,
      )
      .unwrap();

    let artifact = artifacts
      .iter()
      .find(|artifact| artifact.path == Path::new(path))
      .unwrap();

    assert_eq!(artifact.contents, expected);
  }

  case(Editor::Helix, "foo.bar.langue", "grammar bar;");
  case(Editor::Neovim, "langue/foo.bar.langue", "grammar bar;");
  case(Editor::Vscode, "foo.bar.langue", "grammar bar;");
  case(
    Editor::VscodeWasm,
    "src/extension.js",
    indoc! {"
      const { Uri, workspace } = require('vscode');
      const { LanguageClient } = require('vscode-languageclient/browser');
      const { Wasm } = require('@vscode/wasm-wasi/v1');
      const {
        createStdioOptions,
        createUriConverters,
        startServer,
      } = require('@vscode/wasm-wasi-lsp');

      let client;

      exports.activate = async (context) => {
        const wasm = await Wasm.load();

        const read = (path) =>
          workspace.fs.readFile(Uri.joinPath(context.extensionUri, path));

        const server = async () => {
          const grammar = await wasm.createMemoryFileSystem();

          grammar.createFile('foo.langue', await read('foo.langue'));
          grammar.createFile('foo.bar.langue', await read('foo.bar.langue'));

          const process = await wasm.createProcess(
            'foo',
            WebAssembly.compile(await read('langue.wasm')),
            {
              args: ['/grammar/foo.langue'],
              mountPoints: [
                { kind: 'workspaceFolder' },
                { kind: 'memoryFileSystem', fileSystem: grammar, mountPoint: '/grammar' },
              ],
              stdio: createStdioOptions(),
            },
          );

          return startServer(process);
        };

        client = new LanguageClient('foo', 'foo', server, {
          documentSelector: [{ language: 'foo' }],
          uriConverters: createUriConverters(),
        });

        await client.start();
      };

      exports.deactivate = () => client?.stop();
    "},
  );
  case(
    Editor::Zed,
    "src/lib.rs",
    indoc! {r#"
      use {
        std::{env, fs},
        zed_extension_api::{
          Command, Extension, LanguageServerId, Result, Worktree,
          register_extension,
        },
      };

      struct Langue;

      impl Extension for Langue {
        fn language_server_command(
          &mut self,
          _: &LanguageServerId,
          worktree: &Worktree,
        ) -> Result<Command> {
          let command = worktree.which("langue").ok_or("`langue` not found")?;

          let grammar = env::current_dir()
            .map_err(|error| error.to_string())?
            .join("foo.langue");

          fs::write(&grammar, include_str!("../foo.langue"))
            .map_err(|error| error.to_string())?;

          fs::write(
            grammar.with_file_name("foo.bar.langue"),
            include_str!("../foo.bar.langue"),
          )
          .map_err(|error| error.to_string())?;

          let grammar = grammar.to_str().ok_or("invalid grammar path")?;

          Ok(Command {
            command,
            args: vec!["serve".into(), grammar.into()],
            env: Vec::new(),
          })
        }

        fn new() -> Self {
          Self
        }
      }

      register_extension!(Langue);
    "#},
  );
}

#[test]
fn messages() {
  #[track_caller]
  fn case(editor: Editor, path: &str, expected: &str) {
    let artifacts = editor
      .package(
        "grammar foo; Bar = 'baz';",
        Some("> qux\nquux\n"),
        &[],
        "/foo",
        None,
      )
      .unwrap();

    let artifact = artifacts
      .iter()
      .find(|artifact| artifact.path == Path::new(path))
      .unwrap();

    assert_eq!(artifact.contents, expected);
  }

  case(Editor::Helix, "foo.messages", "> qux\nquux\n");
  case(Editor::Neovim, "langue/foo.messages", "> qux\nquux\n");
  case(Editor::Vscode, "foo.messages", "> qux\nquux\n");
  case(
    Editor::VscodeWasm,
    "src/extension.js",
    indoc! {"
      const { Uri, workspace } = require('vscode');
      const { LanguageClient } = require('vscode-languageclient/browser');
      const { Wasm } = require('@vscode/wasm-wasi/v1');
      const {
        createStdioOptions,
        createUriConverters,
        startServer,
      } = require('@vscode/wasm-wasi-lsp');

      let client;

      exports.activate = async (context) => {
        const wasm = await Wasm.load();

        const read = (path) =>
          workspace.fs.readFile(Uri.joinPath(context.extensionUri, path));

        const server = async () => {
          const grammar = await wasm.createMemoryFileSystem();

          grammar.createFile('foo.langue', await read('foo.langue'));
          grammar.createFile('foo.messages', await read('foo.messages'));

          const process = await wasm.createProcess(
            'foo',
            WebAssembly.compile(await read('langue.wasm')),
            {
              args: ['/grammar/foo.langue'],
              mountPoints: [
                { kind: 'workspaceFolder' },
                { kind: 'memoryFileSystem', fileSystem: grammar, mountPoint: '/grammar' },
              ],
              stdio: createStdioOptions(),
            },
          );

          return startServer(process);
        };

        client = new LanguageClient('foo', 'foo', server, {
          documentSelector: [{ language: 'foo' }],
          uriConverters: createUriConverters(),
        });

        await client.start();
      };

      exports.deactivate = () => client?.stop();
    "},
  );
  case(
    Editor::Zed,
    "src/lib.rs",
    indoc! {r#"
      use {
        std::{env, fs},
        zed_extension_api::{
          Command, Extension, LanguageServerId, Result, Worktree,
          register_extension,
        },
      };

      struct Langue;

      impl Extension for Langue {
        fn language_server_command(
          &mut self,
          _: &LanguageServerId,
          worktree: &Worktree,
        ) -> Result<Command> {
          let command = worktree.which("langue").ok_or("`langue` not found")?;

          let grammar = env::current_dir()
            .map_err(|error| error.to_string())?
            .join("foo.langue");

          fs::write(&grammar, include_str!("../foo.langue"))
            .map_err(|error| error.to_string())?;

          fs::write(
            grammar.with_extension("messages"),
            include_str!("../foo.messages"),
          )
          .map_err(|error| error.to_string())?;

          let grammar = grammar.to_str().ok_or("invalid grammar path")?;

          Ok(Command {
            command,
            args: vec!["serve".into(), grammar.into()],
            env: Vec::new(),
          })
        }

        fn new() -> Self {
          Self
        }
      }

      register_extension!(Langue);
    "#},
  );
}

#[test]
fn neovim() {
  let source = "grammar foo; Bar = 'baz';";

  assert_package(
    Editor::Neovim,
    source,
    &[
      (
        "ftdetect/foo.lua",
        "vim.filetype.add({ extension = { foo = 'foo' } })\n",
      ),
      (
        "ftplugin/foo.lua",
        indoc! {"
          vim.bo.expandtab = true
          vim.bo.shiftwidth = 2
          vim.bo.softtabstop = 2
        "},
      ),
      ("langue/foo.langue", source),
      (
        "lsp/langue-foo.lua",
        indoc! {"
          return {
            cmd = {
              'langue',
              'serve',
              vim.api.nvim_get_runtime_file('langue/foo.langue', false)[1],
            },
            filetypes = { 'foo' },
          }
        "},
      ),
      (
        "plugin/foo.lua",
        indoc! {"
          vim.lsp.enable('langue-foo')

          vim.api.nvim_create_autocmd('FileType', {
            pattern = 'foo',
            callback = function()
              pcall(vim.treesitter.start)
            end,
          })
        "},
      ),
      ("queries/foo/folds.scm", ""),
      ("queries/foo/highlights.scm", "\"baz\" @keyword\n"),
      ("queries/foo/locals.scm", ""),
    ],
  );
}

#[test]
fn server() {
  #[track_caller]
  fn case(editor: Editor, path: &str, expected: &str) {
    let artifacts = editor
      .package("grammar foo; Bar = 'baz';", None, &[], "/foo", Some("bar"))
      .unwrap();

    let artifact = artifacts
      .iter()
      .find(|artifact| artifact.path == Path::new(path))
      .unwrap();

    assert_eq!(artifact.contents, expected);
  }

  case(
    Editor::Helix,
    "languages.toml",
    indoc! {r#"
      [[language]]
      name = "foo"
      scope = "source.foo"
      file-types = ["foo"]
      comment-tokens = []
      language-servers = ["langue-foo"]

      [language.indent]
      tab-width = 2
      unit = "  "

      [language-server.langue-foo]
      command = "bar"
      args = ["serve"]

      [[grammar]]
      name = "foo"

      [grammar.source]
      path = "/foo/grammar"
    "#},
  );

  case(
    Editor::Neovim,
    "lsp/langue-foo.lua",
    indoc! {r"
      return {
        cmd = {
          'bar',
          'serve',
        },
        filetypes = { 'foo' },
      }
    "},
  );

  case(
    Editor::Vscode,
    "extension.js",
    indoc! {r"
      const { LanguageClient } = require('vscode-languageclient/node');

      let client;

      exports.activate = (context) => {
        client = new LanguageClient(
          'foo',
          'foo',
          {
            command: 'bar',
            args: ['serve'],
          },
          { documentSelector: [{ language: 'foo' }] },
        );

        return client.start();
      };

      exports.deactivate = () => client?.stop();
    "},
  );

  case(
    Editor::VscodeWasm,
    "src/extension.js",
    indoc! {"
      const { Uri, workspace } = require('vscode');
      const { LanguageClient } = require('vscode-languageclient/browser');
      const { Wasm } = require('@vscode/wasm-wasi/v1');
      const {
        createStdioOptions,
        createUriConverters,
        startServer,
      } = require('@vscode/wasm-wasi-lsp');

      let client;

      exports.activate = async (context) => {
        const wasm = await Wasm.load();

        const read = (path) =>
          workspace.fs.readFile(Uri.joinPath(context.extensionUri, path));

        const server = async () => {
          const grammar = await wasm.createMemoryFileSystem();

          grammar.createFile('foo.langue', await read('foo.langue'));

          const process = await wasm.createProcess(
            'foo',
            WebAssembly.compile(await read('bar')),
            {
              args: ['serve'],
              mountPoints: [
                { kind: 'workspaceFolder' },
                { kind: 'memoryFileSystem', fileSystem: grammar, mountPoint: '/grammar' },
              ],
              stdio: createStdioOptions(),
            },
          );

          return startServer(process);
        };

        client = new LanguageClient('foo', 'foo', server, {
          documentSelector: [{ language: 'foo' }],
          uriConverters: createUriConverters(),
        });

        await client.start();
      };

      exports.deactivate = () => client?.stop();
    "},
  );

  case(
    Editor::Zed,
    "src/lib.rs",
    indoc! {r#"
      use zed_extension_api::{
        Command, Extension, LanguageServerId, Result, Worktree, register_extension,
      };

      struct Langue;

      impl Extension for Langue {
        fn language_server_command(
          &mut self,
          _: &LanguageServerId,
          worktree: &Worktree,
        ) -> Result<Command> {
          let command = worktree.which("bar").ok_or("`bar` not found")?;

          Ok(Command {
            command,
            args: vec!["serve".into()],
            env: Vec::new(),
          })
        }

        fn new() -> Self {
          Self
        }
      }

      register_extension!(Langue);
    "#},
  );
}

#[test]
fn zed() {
  let source = indoc! {r#"
    grammar foo;
    token bar = /"[^"]*"/ @highlight(string);
    trivia baz = /#[^\n]*/ @highlight(comment);
    Qux = '(' bar ')';
  "#};

  assert_package(
    Editor::Zed,
    source,
    &[
      (".gitignore", "/extension.wasm\n/grammars\n/target\n"),
      (
        "Cargo.toml",
        indoc! {r#"
          [package]
          name = "foo"
          version = "0.0.0"
          edition = "2024"

          [lib]
          crate-type = ["cdylib"]

          [dependencies]
          zed_extension_api = "0.7.0"

          [workspace]
        "#},
      ),
      (
        "extension.toml",
        indoc! {r#"
          id = "foo"
          name = "foo"
          version = "0.0.0"
          schema_version = 1
          authors = []
          description = "foo language support"

          [grammars.foo]
          repository = "file:///foo"
          rev = "main"
          path = "grammar"

          [language_servers.langue-foo]
          name = "langue"
          languages = ["foo"]
        "#},
      ),
      ("foo.langue", source),
      (
        "languages/foo/config.toml",
        indoc! {r##"
          name = "foo"
          grammar = "foo"
          path_suffixes = ["foo"]
          line_comments = ["# "]
          tab_size = 2

          [[brackets]]
          start = "("
          end = ")"
          close = true
          newline = true

          [[brackets]]
          start = '"'
          end = '"'
          close = true
          newline = false
        "##},
      ),
      (
        "languages/foo/highlights.scm",
        indoc! {r#"
          "(" @operator
          ")" @operator
          (bar) @string
          (baz) @comment
        "#},
      ),
      (
        "src/lib.rs",
        indoc! {r#"
          use {
            std::{env, fs},
            zed_extension_api::{
              Command, Extension, LanguageServerId, Result, Worktree,
              register_extension,
            },
          };

          struct Langue;

          impl Extension for Langue {
            fn language_server_command(
              &mut self,
              _: &LanguageServerId,
              worktree: &Worktree,
            ) -> Result<Command> {
              let command = worktree.which("langue").ok_or("`langue` not found")?;

              let grammar = env::current_dir()
                .map_err(|error| error.to_string())?
                .join("foo.langue");

              fs::write(&grammar, include_str!("../foo.langue"))
                .map_err(|error| error.to_string())?;

              let grammar = grammar.to_str().ok_or("invalid grammar path")?;

              Ok(Command {
                command,
                args: vec!["serve".into(), grammar.into()],
                env: Vec::new(),
              })
            }

            fn new() -> Self {
              Self
            }
          }

          register_extension!(Langue);
        "#},
      ),
    ],
  );
}
