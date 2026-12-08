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

    let server = format!("langue-{}", compilation.package_name());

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
        "language-servers": [server],
      }],
      "language-server": {
        server: {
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
      [
        Artifact::new(&format!("{name}.langue"), compilation.source),
        Artifact::toml(
          "languages.toml",
          &Self::languages(compilation, root, server),
        ),
      ]
      .into_iter()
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
      .collect(),
    )
  }
}
