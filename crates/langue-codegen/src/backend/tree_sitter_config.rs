use super::*;

pub(crate) struct TreeSitterConfig<'a, 'src> {
  pub(crate) grammar: &'a Grammar<'src>,
  pub(crate) language: &'a Language,
}

impl TreeSitterConfig<'_, '_> {
  pub(crate) fn json(&self) -> Value {
    let name = self.grammar.name.text;

    let mut grammar = json!({
      "name": name,
      "scope": format!("source.{name}"),
      "file-types": [name],
      "injection-regex": format!("^{name}$"),
      "highlights": "queries/highlights.scm",
      "locals": "queries/locals.scm",
      "tags": "queries/tags.scm",
    });

    let injections = TreeSitterInjections {
      grammar: self.grammar,
      language: self.language,
    };

    if !injections.injections().is_empty() {
      grammar["injections"] = "queries/injections.scm".into();
    }

    json!({
      "$schema": "https://tree-sitter.github.io/tree-sitter/assets/schemas/config.schema.json",
      "grammars": [grammar],
      "metadata": {
        "version": "0.1.0",
      },
    })
  }
}
