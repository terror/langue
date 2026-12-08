#![cfg_attr(not(feature = "server"), allow(dead_code))]

use {
  self::{
    action::Action,
    alternative::Alternative,
    analyzer::Analyzer,
    annotation::Annotation,
    annotation_kind::AnnotationKind,
    annotation_target::AnnotationTarget,
    annotations_ext::AnnotationsExt,
    backend::{LanguageConfiguration, TextmateGrammar},
    binding::Binding,
    branch::Branch,
    builder::Builder,
    checkpoint::Checkpoint,
    compilation::{Compilation, CompileResult},
    compiler::Compiler,
    context::Context,
    definition::Definition,
    directive::Directive,
    expression::Expression,
    fixity::Fixity,
    gap::Gap,
    grammar::Grammar,
    header::Header,
    highlights::Highlights,
    hir_ext::HirExt,
    index::Index,
    indexer::Indexer,
    inlined::Inlined,
    interpreter::Interpreter,
    keyword::Keyword,
    kind::Kind,
    kind_declaration::KindDeclaration,
    kind_map::KindMap,
    lexer::Lexer,
    lint::Lint,
    lookahead::{EOF, Lookahead, Sequences},
    lookup::Lookup,
    marker::Marker,
    modes::{DEFAULT_MODE, Modes},
    occurrence::Occurrence,
    operator::Operator,
    parser::Parser,
    pattern::Pattern,
    placement::Placement,
    prefixes::Prefixes,
    printer::Printer,
    production::Production,
    quote::quote,
    range_ext::RangeExt,
    reference::Reference,
    repetition::Repetition,
    rule::Rule,
    scanner::Scanner,
    scope::Scope,
    section::Section,
    sequence::Sequence,
    standard_highlight::StandardHighlight,
    task::Task,
    term::Term,
    terminal::Terminal,
    terminal_id::TerminalId,
    token::Token,
    token_declaration::TokenDeclaration,
    token_kind::TokenKind,
    token_regex::TokenRegex,
    visibility::Visibility,
    vscode_extension::VscodeExtension,
  },
  aho_corasick::AhoCorasick,
  indoc::formatdoc,
  regex_automata::{
    Anchored, Input, MatchKind,
    dfa::{Automaton, StartKind, dense},
    meta,
    util::start,
  },
  regex_syntax::{
    ast, hir,
    hir::literal::{ExtractKind, Extractor, Literal},
  },
  rowan::{
    GreenNode, GreenNodeBuilder, GreenToken, NodeOrToken, TextRange, TextSize,
    WalkEvent,
  },
  serde_json::{Map, Value, json},
  similar::TextDiff,
  std::{
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    env,
    fmt::{self, Display, Formatter},
    fs, io, iter, mem,
    ops::Range,
    path::{Path, PathBuf},
    ptr, slice,
    str::FromStr,
  },
  strum::{Display, EnumString, IntoStaticStr, VariantArray},
};

#[cfg(feature = "server")]
use {
  self::{
    cursor::Cursor, document::Document, entry::Entry, event::Event,
    exports::Exports, outline::Outline, phase::Phase, pool::Pool,
    rope_ext::RopeExt, snapshot::Snapshot, source::Source, symbol::Symbol,
    workspace::Workspace,
  },
  crossbeam_channel::{Receiver, Sender},
  ropey::Rope,
  std::{
    num::NonZero,
    panic::{self, AssertUnwindSafe},
    sync::Arc,
    thread,
  },
};

#[cfg(feature = "mcp")]
use {
  rmcp::{
    Json, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
  },
  schemars::JsonSchema,
  serde::{Deserialize, Serialize},
};

#[cfg(test)]
use self::{
  testing::{AnalyzerTest, assert_tree},
  tree::Tree,
};

#[cfg(feature = "mcp")]
pub use self::mcp_server::McpServer;

#[cfg(feature = "server")]
pub use self::server::Server;

pub use self::{
  analysis::Analysis,
  artifact::Artifact,
  ast_node::AstNode,
  backend::Backend,
  build::build,
  case::Case,
  check::{check, check_and_compile},
  check_context::CheckContext,
  checker::Checker,
  checks::Checks,
  diagnostic::Diagnostic,
  display_tree::DisplayTree,
  edit::Edit,
  editor::Editor,
  failure::Failure,
  fix::Fix,
  fixture::Fixture,
  highlight::Highlight,
  hooks::Hooks,
  label::Label,
  language::Language,
  lexeme::Lexeme,
  parse::Parse,
  sampler::Sampler,
  severity::Severity,
  syntax::{Syntax, SyntaxElement, SyntaxNode, SyntaxToken},
  syntax_kind::SyntaxKind,
  tag::Tag,
};

mod action;
mod alternative;
mod analysis;
mod analyzer;
mod annotation;
mod annotation_kind;
mod annotation_target;
mod annotations_ext;
mod artifact;
mod ast_node;
mod backend;
mod binding;
mod branch;
mod build;
mod builder;
mod case;
mod check;
mod check_context;
mod checker;
mod checkpoint;
mod checks;
mod compilation;
mod compiler;
mod context;
#[cfg(feature = "server")]
mod cursor;
mod definition;
mod diagnostic;
mod directive;
mod display_tree;
#[cfg(feature = "server")]
mod document;
mod edit;
mod editor;
#[cfg(feature = "server")]
mod entry;
#[cfg(feature = "server")]
mod event;
#[cfg(feature = "server")]
mod exports;
mod expression;
mod failure;
mod fix;
mod fixity;
mod fixture;
mod gap;
mod grammar;
mod header;
mod highlight;
mod highlights;
mod hir_ext;
mod hooks;
mod index;
mod indexer;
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
mod lookup;
mod marker;
#[cfg(feature = "mcp")]
mod mcp_server;
mod modes;
mod occurrence;
mod operator;
#[cfg(feature = "server")]
mod outline;
mod parse;
mod parser;
mod pattern;
#[cfg(feature = "server")]
mod phase;
mod placement;
#[cfg(feature = "server")]
mod pool;
mod prefixes;
mod printer;
mod production;
mod quote;
mod range_ext;
mod reference;
mod repetition;
#[cfg(feature = "server")]
mod rope_ext;
mod rule;
mod sampler;
mod scanner;
mod scope;
mod section;
mod sequence;
#[cfg(feature = "server")]
mod server;
mod severity;
#[cfg(feature = "server")]
mod snapshot;
#[cfg(feature = "server")]
mod source;
mod standard_highlight;
#[cfg(feature = "server")]
mod symbol;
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
mod vscode_extension;
#[cfg(feature = "server")]
mod workspace;
