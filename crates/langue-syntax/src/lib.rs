use {
  self::{
    action::Action,
    alternative::Alternative,
    analyzer::Analyzer,
    annotation::Annotation,
    annotation_target::AnnotationTarget,
    annotations_ext::AnnotationsExt,
    argument::Argument,
    assembly::Assembly,
    boundary::Boundary,
    branch::Branch,
    builder::Builder,
    bundle_file::BundleFile,
    bundle_language::BundleLanguage,
    checkpoint::Checkpoint,
    compiler::Compiler,
    context::Context,
    cursor::Cursor,
    directive::{AnnotationKind, Directive},
    dispatch::Dispatch,
    expression::Expression,
    fixity::Fixity,
    frame::Frame,
    grammar::Grammar,
    green_tokens::GreenTokens,
    group::Group,
    highlights::Highlights,
    immediates::Immediates,
    import_declaration::ImportDeclaration,
    indenter::Indenter,
    injections::Injections,
    interpreter::{Interpreter, MAX_DEPTH},
    keyword::Keyword,
    kind_declaration::KindDeclaration,
    kind_map::KindMap,
    kind_set::KindSet,
    language_declaration::LanguageDeclaration,
    layout_declaration::LayoutDeclaration,
    lexer::Lexer,
    line::Line,
    loader::Loader,
    lookahead::{EOF, Lookahead, Sequences},
    member::Member,
    mode_declaration::ModeDeclaration,
    mode_dfa::ModeDfa,
    mode_table::ModeTable,
    modes::{DEFAULT_MODE, Modes},
    operator::Operator,
    parser::Parser,
    pattern::Pattern,
    piece::Piece,
    prefixes::Prefixes,
    production::Production,
    region::Region,
    repetition::Repetition,
    rule::Rule,
    scanner::Scanner,
    sequence::Sequence,
    standard_highlight::StandardHighlight,
    stop::Stop,
    task::Task,
    term::Term,
    terminal::Terminal,
    terminal_id::TerminalId,
    token::Token,
    token_declaration::TokenDeclaration,
    token_kind::TokenKind,
    token_regex::TokenRegex,
    token_slice::TokenSlice,
    trace::Trace,
    vocabulary_node::VocabularyNode,
    walk::Walk,
  },
  aho_corasick::AhoCorasick,
  regex_automata::{
    Anchored, Input, MatchError, MatchKind,
    dfa::{Automaton, StartKind, dense},
    meta,
    util::{alphabet::Unit, primitives::StateID, start},
  },
  regex_syntax::{ast, hir},
  rowan::{
    Children, GreenNode, GreenNodeBuilder, GreenNodeData, GreenToken,
    NodeOrToken, TextRange, TextSize, WalkEvent,
  },
  rustc_hash::{FxHashMap, FxHasher},
  similar::{Algorithm, DiffTag, capture_diff_slices},
  std::{
    cell::{Cell, RefCell},
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    convert::Infallible,
    fmt::{self, Display, Formatter},
    fs,
    hash::{Hash, Hasher},
    io, iter,
    marker::PhantomData,
    mem,
    ops::Range,
    path::{Component, Path, PathBuf},
    rc::Rc,
    slice,
    str::FromStr,
    sync::{Arc, OnceLock},
  },
  strum::{
    Display, EnumDiscriminants, EnumIter, EnumString, IntoEnumIterator,
    IntoStaticStr, VariantArray,
  },
};

use self::{
  capture::Capture, message_entry::MessageEntry, repairer::Repairer,
  rewriter::Rewriter, skeleton::Skeleton,
};

#[cfg(test)]
use self::{
  testing::{AnalyzerTest, assert_tree},
  tree::Tree,
};

pub use self::{
  ast_node::AstNode,
  ast_ptr::AstPtr,
  binding::Binding,
  bump::Bump,
  bundle::Bundle,
  catalogue::Catalogue,
  change::Change,
  check::{check, check_and_compile},
  comparison::Comparison,
  coverage::Coverage,
  decoder::Decoder,
  dfa_table::DfaTable,
  diagnostic::Diagnostic,
  differ::Differ,
  display_diagnostic::DisplayDiagnostic,
  display_tree::DisplayTree,
  edit::Edit,
  file_id::FileId,
  fix::Fix,
  highlight::Highlight,
  injection::Injection,
  kind::Kind,
  label::Label,
  language::Language,
  layout::Layout,
  lexeme::Lexeme,
  lint::Lint,
  merge::Merge,
  merger::Merger,
  origin::Origin,
  parse::Parse,
  placement::Placement,
  point::Point,
  point_kind::PointKind,
  position::Position,
  reducer::Reducer,
  rewrite::Rewrite,
  rewrite_error::RewriteError,
  rule_summary::RuleSummary,
  sampler::Sampler,
  search::Search,
  search_match::Match,
  segment::Segment,
  severity::Severity,
  spaced::spaced,
  splice::Splice,
  state::State,
  summary::Summary,
  syntax::{Syntax, SyntaxElement, SyntaxNode, SyntaxNodePtr, SyntaxToken},
  syntax_editor::SyntaxEditor,
  syntax_kind::SyntaxKind,
  tag::Tag,
  token_summary::TokenSummary,
  viability::Viability,
  visibility::Visibility,
  vocabulary::Vocabulary,
};

#[doc(hidden)]
pub mod internal {
  pub use crate::{
    action::Action,
    alternative::Alternative,
    annotation::Annotation,
    annotations_ext::AnnotationsExt,
    context::Context,
    directive::{AnnotationKind, Directive},
    display_diagnostic::DisplayDiagnostic,
    expression::Expression,
    fixity::Fixity,
    grammar::Grammar,
    highlights::Highlights,
    hir_ext::HirExt,
    inlined::Inlined,
    language_declaration::LanguageDeclaration,
    layout_declaration::LayoutDeclaration,
    lookahead::{Lookahead, Sequences},
    mode_declaration::ModeDeclaration,
    modes::Modes,
    parser::Parser,
    pattern::Pattern,
    quote::quote,
    rule::Rule,
    sequence::Sequence,
    standard_highlight::StandardHighlight,
    terminal_id::TerminalId,
    token::Token,
    token_declaration::TokenDeclaration,
    token_kind::TokenKind,
    token_regex::TokenRegex,
  };
}

mod action;
mod alternative;
mod analyzer;
mod annotation;
mod annotation_kind;
mod annotation_target;
mod annotations_ext;
mod argument;
mod assembly;
mod ast_node;
mod ast_ptr;
mod binding;
mod boundary;
mod branch;
mod builder;
mod bump;
mod bundle;
mod bundle_file;
mod bundle_language;
mod capture;
mod catalogue;
mod change;
mod check;
mod checkpoint;
mod comparison;
mod compiler;
mod context;
mod coverage;
mod cursor;
mod decoder;
mod dfa_table;
mod diagnostic;
mod differ;
mod directive;
mod dispatch;
mod display_diagnostic;
mod display_tree;
mod edit;
mod expression;
mod file_id;
mod fix;
mod fixity;
mod frame;
mod grammar;
mod green_tokens;
mod group;
mod highlight;
mod highlights;
mod hir_ext;
mod immediates;
mod import_declaration;
mod indenter;
mod injection;
mod injections;
mod inlined;
mod interpreter;
mod keyword;
mod kind;
mod kind_declaration;
mod kind_map;
mod kind_set;
mod label;
mod language;
mod language_declaration;
mod layout;
mod layout_declaration;
mod lexeme;
mod lexer;
mod line;
mod lint;
mod loader;
mod lookahead;
mod member;
mod merge;
mod merger;
mod message_entry;
mod mode_declaration;
mod mode_dfa;
mod mode_table;
mod modes;
mod operator;
mod origin;
mod parse;
mod parser;
mod pattern;
mod piece;
mod placement;
mod point;
mod point_kind;
mod position;
mod prefixes;
mod production;
mod quote;
mod reducer;
mod region;
mod repairer;
mod repetition;
mod rewrite;
mod rewrite_error;
mod rewriter;
mod rule;
mod rule_summary;
mod sampler;
mod scanner;
mod search;
mod search_match;
mod segment;
mod sequence;
mod severity;
mod skeleton;
mod spaced;
mod splice;
mod standard_highlight;
mod state;
mod stop;
mod summary;
mod syntax;
mod syntax_editor;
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
mod token_slice;
mod token_summary;
mod trace;
#[cfg(test)]
mod tree;
mod viability;
mod visibility;
mod vocabulary;
mod vocabulary_node;
mod walk;
