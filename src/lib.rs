use {
  analyzer::Analyzer,
  grammar::Grammar,
  lexer::Lexer,
  parser::Parser,
  regex_syntax::{ast, hir},
  rule::Rule,
  std::{
    collections::{HashMap, HashSet},
    fmt::{self, Display, Formatter},
    mem,
    ops::Range,
  },
  token::Token,
  token_kind::TokenKind,
};

pub use {check::check, diagnostic::Diagnostic, severity::Severity};

mod analyzer;
mod check;
mod diagnostic;
mod grammar;
mod lexer;
mod parser;
mod rule;
mod severity;
mod token;
mod token_kind;
