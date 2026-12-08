use {
  self::gap::Gap,
  langue_syntax::{
    Diagnostic, Language, Lexeme, SyntaxElement, SyntaxKind, SyntaxNode,
    SyntaxToken,
  },
  rowan::NodeOrToken,
  std::{collections::HashMap, iter, ops::Range},
};

pub use self::printer::format;

mod gap;
mod printer;
