use {
  aho_corasick::AhoCorasick,
  regex_automata::{
    Anchored, Input, MatchKind,
    dfa::{Automaton, StartKind, dense},
    meta,
    util::start,
  },
  regex_syntax::{ast, hir},
  rowan::{
    GreenNode, GreenNodeBuilder, GreenToken, NodeOrToken, TextRange, TextSize,
    WalkEvent,
  },
  std::{
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    fmt::{self, Display, Formatter},
    iter, mem,
    ops::Range,
    slice,
    str::FromStr,
  },
  strum::{
    Display, EnumDiscriminants, EnumIter, EnumString, IntoEnumIterator,
    IntoStaticStr, VariantArray,
  },
};

#[cfg(test)]
use self::{
  testing::{AnalyzerTest, assert_tree},
  tree::Tree,
};

pub use self::{
  action::Action,
  alternative::Alternative,
  analyzer::Analyzer,
  annotation::Annotation,
  annotation_target::AnnotationTarget,
  annotations_ext::AnnotationsExt,
  ast_node::AstNode,
  binding::Binding,
  branch::Branch,
  builder::Builder,
  check::{check, check_and_compile},
  checkpoint::Checkpoint,
  compiler::Compiler,
  context::Context,
  diagnostic::Diagnostic,
  directive::{AnnotationKind, Directive},
  display_diagnostic::DisplayDiagnostic,
  display_tree::DisplayTree,
  edit::Edit,
  expression::Expression,
  fix::Fix,
  fixity::Fixity,
  grammar::Grammar,
  highlight::Highlight,
  highlights::Highlights,
  hir_ext::HirExt,
  inlined::Inlined,
  interpreter::Interpreter,
  keyword::Keyword,
  kind::Kind,
  kind_declaration::KindDeclaration,
  kind_map::KindMap,
  label::Label,
  language::Language,
  lexeme::Lexeme,
  lexer::Lexer,
  lint::Lint,
  lookahead::{EOF, Lookahead, Sequences},
  modes::{DEFAULT_MODE, Modes},
  operator::Operator,
  parse::Parse,
  parser::Parser,
  pattern::Pattern,
  placement::Placement,
  position::Position,
  prefixes::Prefixes,
  production::Production,
  quote::quote,
  range_ext::RangeExt,
  repetition::Repetition,
  rule::Rule,
  sampler::Sampler,
  scanner::Scanner,
  sequence::Sequence,
  severity::Severity,
  standard_highlight::StandardHighlight,
  syntax::{Syntax, SyntaxElement, SyntaxNode, SyntaxToken},
  syntax_kind::SyntaxKind,
  tag::Tag,
  task::Task,
  term::Term,
  terminal::Terminal,
  terminal_id::TerminalId,
  token::Token,
  token_declaration::TokenDeclaration,
  token_kind::TokenKind,
  token_regex::TokenRegex,
  visibility::Visibility,
};

mod action;
mod alternative;
mod analyzer;
mod annotation;
mod annotation_kind;
mod annotation_target;
mod annotations_ext;
mod ast_node;
mod binding;
mod branch;
mod builder;
mod check;
mod checkpoint;
mod compiler;
mod context;
mod diagnostic;
mod directive;
mod display_diagnostic;
mod display_tree;
mod edit;
mod expression;
mod fix;
mod fixity;
mod grammar;
mod highlight;
mod highlights;
mod hir_ext;
mod inlined;
mod interpreter;
mod keyword;
mod kind;
mod kind_declaration;
mod kind_map;
mod label;
mod language;
mod lexeme;
mod lexer;
mod lint;
mod lookahead;
mod modes;
mod operator;
mod parse;
mod parser;
mod pattern;
mod placement;
mod position;
mod prefixes;
mod production;
mod quote;
mod range_ext;
mod repetition;
mod rule;
mod sampler;
mod scanner;
mod sequence;
mod severity;
mod standard_highlight;
mod syntax;
mod syntax_kind;
mod tag;
mod task;
mod term;
mod terminal;
mod terminal_id;
#[cfg(test)]
mod testing;
mod token;
mod token_declaration;
mod token_kind;
mod token_regex;
#[cfg(test)]
mod tree;
mod visibility;
