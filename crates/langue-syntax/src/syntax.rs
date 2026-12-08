use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Syntax {}

impl rowan::Language for Syntax {
  type Kind = SyntaxKind;

  fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
    SyntaxKind(raw.0)
  }

  fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
    kind.into()
  }
}

pub type SyntaxElement = rowan::SyntaxElement<Syntax>;

pub type SyntaxNode = rowan::SyntaxNode<Syntax>;

pub type SyntaxNodePtr = rowan::ast::SyntaxNodePtr<Syntax>;

pub type SyntaxToken = rowan::SyntaxToken<Syntax>;
