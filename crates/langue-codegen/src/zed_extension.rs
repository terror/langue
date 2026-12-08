use super::*;

pub(crate) struct ZedExtension;

impl ZedExtension {
  fn bundled_library(
    name: &str,
    messages: bool,
    languages: &[(String, String)],
  ) -> String {
    formatdoc! {r#"
      use {{
        std::{{env, fs}},
        zed_extension_api::{{
          Command, Extension, LanguageServerId, Result, Worktree,
          register_extension,
        }},
      }};

      struct Langue;

      impl Extension for Langue {{
        fn language_server_command(
          &mut self,
          _: &LanguageServerId,
          worktree: &Worktree,
        ) -> Result<Command> {{
          let command = worktree.which("langue").ok_or("`langue` not found")?;

          let grammar = env::current_dir()
            .map_err(|error| error.to_string())?
            .join("{name}.langue");

          fs::write(&grammar, include_str!("../{name}.langue"))
            .map_err(|error| error.to_string())?;{messages}{languages}

          let grammar = grammar.to_str().ok_or("invalid grammar path")?;

          Ok(Command {{
            command,
            args: vec!["serve".into(), grammar.into()],
            env: Vec::new(),
          }})
        }}

        fn new() -> Self {{
          Self
        }}
      }}

      register_extension!(Langue);
    "#, messages = if messages {
      format!(
        "\n\n    fs::write(\n      grammar.with_extension(\"messages\"),\n      include_str!(\"../{name}.messages\"),\n    )\n    .map_err(|error| error.to_string())?;"
      )
    } else {
      String::new()
    }, languages = languages
      .iter()
      .map(|(path, _)| format!(
        "\n\n    fs::write(\n      grammar.with_file_name(\"{path}\"),\n      include_str!(\"../{path}\"),\n    )\n    .map_err(|error| error.to_string())?;"
      ))
      .collect::<Vec<String>>()
      .concat()}
  }

  fn config(compilation: &Compilation) -> Value {
    let name = compilation.name();

    let configuration = LanguageConfiguration::new(compilation);

    let brackets = configuration
      .brackets()
      .into_iter()
      .map(|[start, end]| {
        json!({ "start": start, "end": end, "close": true, "newline": true })
      });

    let quotes = configuration.quotes().into_iter().map(|[start, end]| {
      json!({ "start": start, "end": end, "close": true, "newline": false })
    });

    let line_comments = configuration
      .line_comment()
      .map(|comment| format!("{comment} "))
      .into_iter()
      .collect::<Vec<String>>();

    json!({
      "name": name,
      "grammar": name,
      "path_suffixes": [name],
      "line_comments": line_comments,
      "tab_size": compilation.language.indent,
      "brackets": brackets.chain(quotes).collect::<Vec<Value>>(),
    })
  }

  fn external_library(server: &str) -> String {
    formatdoc! {r#"
      use zed_extension_api::{{
        Command, Extension, LanguageServerId, Result, Worktree, register_extension,
      }};

      struct Langue;

      impl Extension for Langue {{
        fn language_server_command(
          &mut self,
          _: &LanguageServerId,
          worktree: &Worktree,
        ) -> Result<Command> {{
          let command = worktree.which({server:?}).ok_or({missing:?})?;

          Ok(Command {{
            command,
            args: vec!["serve".into()],
            env: Vec::new(),
          }})
        }}

        fn new() -> Self {{
          Self
        }}
      }}

      register_extension!(Langue);
    "#, missing = format!("`{server}` not found")}
  }

  fn library(
    name: &str,
    messages: bool,
    languages: &[(String, String)],
    server: Option<&str>,
  ) -> String {
    match server {
      Some(server) => Self::external_library(server),
      None => Self::bundled_library(name, messages, languages),
    }
  }

  fn manifest(compilation: &Compilation, root: &str) -> Value {
    let name = compilation.name();

    let id = compilation.package_name();

    json!({
      "id": id,
      "name": name,
      "version": "0.0.0",
      "schema_version": 1,
      "authors": [],
      "description": format!("{name} language support"),
      "grammars": {
        name: {
          "repository": format!("file://{root}"),
          "rev": "main",
          "path": "grammar",
        },
      },
      "language_servers": {
        format!("langue-{id}"): {
          "name": "langue",
          "languages": [name],
        },
      },
    })
  }

  pub(crate) fn package(
    compilation: &Compilation,
    root: &str,
    server: Option<&str>,
  ) -> CompileResult<Vec<Artifact>> {
    let name = compilation.name();

    let grammar = TreeSitterGrammar::artifacts(compilation)?
      .into_iter()
      .map(|artifact| artifact.nest("grammar"));

    let highlights = TreeSitterHighlights {
      grammar: compilation.context.grammar(),
      language: compilation.language,
    };

    let language = format!("languages/{name}");

    Ok(
      [
        Artifact::new(".gitignore", "/extension.wasm\n/grammars\n/target\n"),
        Artifact::toml(
          "Cargo.toml",
          &json!({
            "package": {
              "name": compilation.package_name(),
              "version": "0.0.0",
              "edition": "2024",
            },
            "lib": { "crate-type": ["cdylib"] },
            "dependencies": { "zed_extension_api": "0.7.0" },
            "workspace": {},
          }),
        ),
        Artifact::toml("extension.toml", &Self::manifest(compilation, root)),
      ]
      .into_iter()
      .chain(compilation.sources(""))
      .chain(grammar)
      .chain([
        Artifact::toml(
          &format!("{language}/config.toml"),
          &Self::config(compilation),
        ),
        Artifact::new(&format!("{language}/highlights.scm"), highlights),
      ])
      .chain(TreeSitterInjections::artifact(
        compilation,
        &format!("{language}/injections.scm"),
      ))
      .chain([Artifact::new(
        "src/lib.rs",
        Self::library(
          name,
          compilation.messages.is_some(),
          compilation.languages,
          server,
        ),
      )])
      .collect(),
    )
  }
}
