use super::*;

pub(crate) struct TreeSitterInjections<'a, 'src> {
  pub(crate) grammar: &'a Grammar<'src>,
  pub(crate) language: &'a Language,
}

impl<'a, 'src> TreeSitterInjections<'a, 'src> {
  pub(crate) fn artifact(
    compilation: &Compilation,
    path: &str,
  ) -> Option<Artifact> {
    let injections = TreeSitterInjections {
      grammar: compilation.context.grammar(),
      language: compilation.language,
    };

    (!injections.injections().is_empty())
      .then(|| Artifact::new(path, injections))
  }

  fn content(&self, mode: usize) -> Vec<&'a TokenDeclaration<'src>> {
    self
      .grammar
      .tokens
      .iter()
      .filter(|token| {
        let kind = self.kind(token);

        self.language.modes.active(kind, mode)
          && self.language.modes.action(kind).is_none()
      })
      .collect()
  }

  pub(crate) fn injections(&self) -> Vec<(&'src str, &'a str)> {
    self
      .grammar
      .tokens
      .iter()
      .filter_map(|token| {
        let language = match self.language.injection(self.kind(token)) {
          Some(language) => language,
          None => self.mode_injection(token)?,
        };

        Some((token.name.text, language))
      })
      .collect()
  }

  fn kind(&self, token: &TokenDeclaration) -> SyntaxKind {
    self
      .language
      .kind(token.name.text)
      .unwrap_or(SyntaxKind::ERROR_TOKEN)
  }

  fn mode_injection(&self, token: &TokenDeclaration) -> Option<&'a str> {
    let kind = self.kind(token);

    if self.language.modes.action(kind).is_some() {
      return None;
    }

    let modes = (0..=self.grammar.modes.len())
      .filter(|mode| self.language.modes.active(kind, *mode))
      .collect::<Vec<usize>>();

    let language = self.language.mode_injection(*modes.first()?)?;

    modes
      .iter()
      .all(|mode| {
        self.language.mode_injection(*mode) == Some(language)
          && self.content(*mode).len() == 1
      })
      .then_some(language)
  }

  pub(crate) fn unsupported(&self) -> Vec<Diagnostic> {
    self
      .grammar
      .modes
      .iter()
      .enumerate()
      .filter_map(|(index, mode)| {
        let language = self.language.mode_injection(index + 1)?;

        let content = self.content(index + 1);

        if content.is_empty()
          || content
            .iter()
            .all(|token| self.mode_injection(token).is_some())
        {
          return None;
        }

        Some(
          Diagnostic::warning(
            format!(
              "exporting mode `{}` to Tree-sitter without injecting `{language}`, \
              since Tree-sitter can only inject a mode that matches a single token",
              mode.name.text,
            ),
            mode.name.range(),
          )
          .code("export"),
        )
      })
      .collect()
  }
}

impl Display for TreeSitterInjections<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (token, language) in self.injections() {
      writeln!(f, "(({token}) @injection.content")?;
      writeln!(f, "  (#set! injection.language {}))", quote(language, '"'))?;
    }

    Ok(())
  }
}
