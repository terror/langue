use {
  lexer::Lexer,
  parser::Parser,
  regex_syntax::{ast, hir},
  std::{
    fmt::{self, Display, Formatter},
    ops::Range,
  },
  token::Token,
  token_kind::TokenKind,
};

pub use {check::check, diagnostic::Diagnostic};

mod check;
mod diagnostic;
mod lexer;
mod parser;
mod token;
mod token_kind;
