use {lexer::Lexer, std::ops::Range, token::Token, token_kind::TokenKind};

pub use {check::check, diagnostic::Diagnostic};

mod check;
mod diagnostic;
mod lexer;
mod token;
mod token_kind;
