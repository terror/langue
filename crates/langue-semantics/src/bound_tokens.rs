use super::*;

#[derive(Debug, Default)]
pub(crate) struct BoundTokens {
  pub(crate) definitions: Vec<SyntaxToken>,
  pub(crate) references: Vec<SyntaxToken>,
}

impl BoundTokens {
  pub(crate) fn push(&mut self, parse: &Parse, token: &SyntaxToken) {
    match parse.binding(token.text_range().start().into()) {
      _ if token.text().is_empty() => {}
      Some(Binding::Definition { .. }) => self.definitions.push(token.clone()),
      Some(Binding::Reference { .. }) => self.references.push(token.clone()),
      Some(Binding::Import) | None => {}
    }
  }
}
