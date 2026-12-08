use super::*;

pub(crate) struct HelixConfig;

impl HelixConfig {
  fn languages(
    compilation: &Compilation,
    root: &str,
    server: Option<&str>,
  ) -> Value {
    let name = compilation.name();

    let (command, args) = match server {
      Some(server) => (server.to_owned(), vec!["serve".to_owned()]),
      None => (
        "langue".to_owned(),
        vec!["serve".to_owned(), format!("{root}/{name}.langue")],
      ),
    };

    let id = format!("langue-{}", compilation.package_name());

    let comment_tokens = LanguageConfiguration::new(compilation)
      .line_comment()
      .into_iter()
      .collect::<Vec<String>>();

    json!({
      "language": [{
        "name": name,
        "scope": format!("source.{name}"),
        "file-types": [name],
        "comment-tokens": comment_tokens,
        "indent": {
          "tab-width": compilation.language.indent,
          "unit": " ".repeat(compilation.language.indent),
        },
        "language-servers": [id],
      }],
      "language-server": {
        id: {
          "command": command,
          "args": args,
        },
      },
      "grammar": [{
        "name": name,
        "source": { "path": format!("{root}/grammar") },
      }],
    })
  }

  pub(crate) fn package(
    compilation: &Compilation,
    root: &str,
    server: Option<&str>,
  ) -> CompileResult<Vec<Artifact>> {
    let name = compilation.name();

    let context = compilation.context;

    let grammar = TreeSitterGrammar::artifacts(compilation)?
      .into_iter()
      .map(|artifact| artifact.nest("grammar"));

    let queries = format!("runtime/queries/{name}");

    Ok(
      compilation
        .sources("")
        .into_iter()
        .chain([Artifact::toml(
          "languages.toml",
          &Self::languages(compilation, root, server),
        )])
        .chain(grammar)
        .chain([
          Artifact::new(
            &format!("{queries}/highlights.scm"),
            TreeSitterHighlights {
              grammar: context.grammar(),
              language: compilation.language,
            },
          ),
          Artifact::new(
            &format!("{queries}/locals.scm"),
            TreeSitterLocals { context },
          ),
        ])
        .chain(TreeSitterInjections::artifact(
          compilation,
          &format!("{queries}/injections.scm"),
        ))
        .collect(),
    )
  }
}
