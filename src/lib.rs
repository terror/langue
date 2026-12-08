use {
  self::{
    assertion::Assertion, assertions::Assertions, block::Block,
    compiled::Compiled, context::Context, expectation::Expectation,
    group::Group, header::Header, heading::Heading, inspector::Inspector,
    markdown_state::MarkdownState, marker::Marker,
    marker_comment::MarkerComment, outcome::Outcome, owner::Owner,
    section::Section, target::Target, unit::Unit,
  },
  langue_semantics::internal::{Index, Project, Reference},
  langue_syntax::internal::Parser,
  rowan::{NodeOrToken, TextSize},
  similar::TextDiff,
  std::{
    cell::LazyCell,
    collections::{BTreeSet, HashMap, HashSet},
    fmt::{self, Display, Formatter},
    iter, mem,
    ops::Range,
    path::{Component, Path, PathBuf},
    str::FromStr,
    sync::LazyLock,
  },
  strum::{Display, EnumString, IntoStaticStr},
};

#[cfg(feature = "server")]
use langue_lsp::internal::Probe;

#[cfg(test)]
use self::warning::Warning;

#[cfg(feature = "json")]
use {schemars::JsonSchema, serde::Serialize, std::collections::BTreeMap};

#[cfg(feature = "mcp")]
use {
  self::json::{
    Changes, Decoding, Diagnostics, Formatted, Matches, Merged, Span,
    SyntaxTree,
  },
  rmcp::{
    Json, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
  },
  serde::Deserialize,
  std::{env, io},
};

#[cfg(feature = "mcp")]
pub use self::mcp_server::McpServer;

#[cfg(feature = "server")]
pub use langue_lsp::Server;

pub use langue_syntax::{
  AstNode, AstPtr, Binding, Bump, Bundle, Catalogue, Change, Comparison,
  Coverage, Decoder, Diagnostic, Differ, DisplayDiagnostic, DisplayTree, Edit,
  FileId, Fix, Highlight, Injection, Kind, Label, Language, Lexeme, Lint,
  Match, Merge, Merger, Origin, Parse, Placement, Point, PointKind, Position,
  Reducer, Rewrite, RewriteError, RuleSummary, Sampler, Search, Segment,
  Severity, Splice, State, Summary, Syntax, SyntaxEditor, SyntaxElement,
  SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken, Tag, TokenSummary,
  Viability, Visibility, Vocabulary, check, check_and_compile, spaced,
};

pub use langue_codegen::{Artifact, Backend, Editor, build};

pub use langue_fmt::{format, format_node};

pub use langue_semantics::{
  Analysis, CheckContext, Checker, Checks, Definition, Hooks,
  ProjectRewriteError, Resolution, Semantics, diff, hygiene, merge,
  rewrite_project,
};

pub use self::{
  case::Case, failure::Failure, fixture::Fixture, input::Input,
  markdown::Markdown, workspace::Workspace,
};

pub const LANGUE_GRAMMAR: &str = include_str!("../examples/langue.langue");
mod assertion;
mod assertions;
mod block;
mod case;
mod compiled;
mod context;
mod expectation;
mod failure;
mod fixture;
mod group;
mod header;
mod heading;
mod input;
mod inspector;
#[cfg(feature = "json")]
pub mod json;
mod markdown;
mod markdown_state;
mod marker;
mod marker_comment;
#[cfg(feature = "mcp")]
mod mcp_server;
mod outcome;
mod owner;
mod section;
mod target;
mod unit;
#[cfg(test)]
mod warning;
mod workspace;
