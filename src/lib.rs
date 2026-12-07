use {
  analyzer::Analyzer,
  grammar::Grammar,
  lexer::Lexer,
  parser::Parser,
  regex_syntax::{ast, hir},
  std::{
    collections::HashSet,
    fmt::{self, Display, Formatter},
    ops::Range,
  },
  token::Token,
  token_kind::TokenKind,
};

pub use {check::check, diagnostic::Diagnostic};

mod analyzer;
mod check;
mod diagnostic;
mod grammar;
mod lexer;
mod parser;
mod token;
mod token_kind;
