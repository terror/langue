use super::*;

pub(crate) struct TreeSitterInjections<'a, 'src> {
  pub(crate) grammar: &'a Grammar<'src>,
}

impl<'src> TreeSitterInjections<'_, 'src> {
  pub(crate) fn injections(
    &self,
  ) -> impl Iterator<Item = (Token<'src>, Token<'src>)> {
    self
      .grammar
      .tokens
      .iter()
      .filter_map(|token| Some((token.name, token.annotations.injection()?)))
  }
}

impl Display for TreeSitterInjections<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (token, language) in self.injections() {
      writeln!(f, "(({}) @injection.content", token.text)?;
      writeln!(
        f,
        "  (#set! injection.language {}))",
        quote(language.text, '"')
      )?;
    }

    Ok(())
  }
}
