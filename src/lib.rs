#![cfg_attr(not(feature = "server"), allow(dead_code))]

use {
  self::{
    backend::{LanguageConfiguration, TextmateGrammar},
    compilation::{Compilation, CompileResult},
    gap::Gap,
    header::Header,
    marker::Marker,
    section::Section,
    vscode_extension::VscodeExtension,
  },
  indoc::formatdoc,
  langue_semantics::{Index, Occurrence},
  langue_syntax::{
    Action, Alternative, AnnotationKind, AnnotationsExt, Context, Directive,
    Expression, Fixity, Grammar, HirExt, Inlined, Lookahead, Parser, Pattern,
    Position, Rule, Sequences, StandardHighlight, TerminalId, TokenDeclaration,
    TokenKind, TokenRegex, quote,
  },
  regex_syntax::{
    hir,
    hir::literal::{ExtractKind, Extractor, Literal},
  },
  rowan::{NodeOrToken, TextSize},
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
use {
  self::rope_ext::RopeExt,
  langue_semantics::{Definition, Indexer, Lookup, Reference},
  langue_syntax::{Binding, Kind},
  ropey::Rope,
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

#[cfg(feature = "mcp")]
pub use self::mcp_server::McpServer;

#[cfg(feature = "server")]
pub use self::server::Server;

pub use langue_syntax::{
  AstNode, Diagnostic, DisplayTree, Edit, Fix, Highlight, Label, Language,
  Lexeme, Lint, Parse, Sampler, Severity, Syntax, SyntaxElement, SyntaxKind,
  SyntaxNode, SyntaxToken, Tag, check, check_and_compile,
};

pub use langue_semantics::{Analysis, CheckContext, Checker, Checks, Hooks};

pub use self::{
  artifact::Artifact, backend::Backend, build::build, case::Case,
  editor::Editor, failure::Failure, fixture::Fixture, printer::format,
};

mod artifact;
mod backend;
mod build;
mod case;
mod compilation;
mod editor;
mod failure;
mod fixture;
mod gap;
mod header;
mod marker;
#[cfg(feature = "mcp")]
mod mcp_server;
mod printer;
#[cfg(feature = "server")]
mod rope_ext;
mod section;
#[cfg(feature = "server")]
mod server;
mod vscode_extension;
