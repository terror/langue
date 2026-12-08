#![cfg_attr(not(feature = "server"), allow(dead_code))]

use {
  self::{
    backend::{LanguageConfiguration, TextmateGrammar},
    compilation::{Compilation, CompileResult},
    definition::Definition,
    gap::Gap,
    header::Header,
    index::Index,
    indexer::Indexer,
    lookup::Lookup,
    marker::Marker,
    occurrence::Occurrence,
    reference::Reference,
    scope::Scope,
    section::Section,
    vscode_extension::VscodeExtension,
  },
  indoc::formatdoc,
  langue_syntax::{
    Action, Alternative, AnnotationKind, AnnotationsExt, Binding, Context,
    Directive, Expression, Fixity, Grammar, HirExt, Inlined, Kind, Lookahead,
    Parser, Pattern, Placement, Position, RangeExt, Rule, Sequences,
    StandardHighlight, TerminalId, TokenDeclaration, TokenKind, TokenRegex,
    Visibility, quote,
  },
  regex_syntax::{
    hir,
    hir::literal::{ExtractKind, Extractor, Literal},
  },
  rowan::{NodeOrToken, TextSize, WalkEvent},
  serde_json::{Map, Value, json},
  similar::TextDiff,
  std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    env,
    fmt::{self, Display, Formatter},
    fs, io, iter,
    ops::Range,
    path::{Path, PathBuf},
    ptr,
    str::FromStr,
  },
  strum::{Display, EnumIter, EnumString},
};

#[cfg(feature = "server")]
use {self::rope_ext::RopeExt, ropey::Rope};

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

#[cfg(feature = "mcp")]
pub use self::mcp_server::McpServer;

#[cfg(feature = "server")]
pub use self::server::Server;

pub use langue_syntax::{
  AstNode, Diagnostic, DisplayTree, Edit, Fix, Highlight, Label, Language,
  Lexeme, Lint, Parse, Sampler, Severity, Syntax, SyntaxElement, SyntaxKind,
  SyntaxNode, SyntaxToken, Tag, check, check_and_compile,
};

pub use self::{
  analysis::Analysis, artifact::Artifact, backend::Backend, build::build,
  case::Case, check_context::CheckContext, checker::Checker, checks::Checks,
  editor::Editor, failure::Failure, fixture::Fixture, hooks::Hooks,
  printer::format,
};

mod analysis;
mod artifact;
mod backend;
mod build;
mod case;
mod check_context;
mod checker;
mod checks;
mod compilation;
mod definition;
mod editor;
mod failure;
mod fixture;
mod gap;
mod header;
mod hooks;
mod index;
mod indexer;
mod lookup;
mod marker;
#[cfg(feature = "mcp")]
mod mcp_server;
mod occurrence;
mod printer;
mod reference;
#[cfg(feature = "server")]
mod rope_ext;
mod scope;
mod section;
#[cfg(feature = "server")]
mod server;
mod vscode_extension;
