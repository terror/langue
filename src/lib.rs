use {
  compile_error::CompileError,
  compile_error_kind::CompileErrorKind,
  keyword::Keyword,
  lexer::Lexer,
  list::List,
  parser::Parser,
  std::{
    collections::BTreeSet,
    fmt::{self, Display, Formatter},
    ops::Range,
    str::Chars,
  },
  token::Token,
  token_kind::TokenKind,
};

pub use {check::check, diagnostic::Diagnostic};

type CompileResult<'src, T = ()> = Result<T, CompileError<'src>>;

mod check;
mod compile_error;
mod compile_error_kind;
mod diagnostic;
mod keyword;
mod lexer;
mod list;
mod parser;
mod token;
mod token_kind;
