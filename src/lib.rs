use {
  self::{
    assertions::Assertions,
    header::Header,
    inspector::Inspector,
    marker::{Assertion, Marker},
    section::Section,
  },
  langue_semantics::internal::Index,
  langue_syntax::internal::Parser,
  rowan::{NodeOrToken, TextSize},
  similar::TextDiff,
  std::{
    cell::LazyCell,
    collections::{BTreeSet, HashMap, HashSet},
    fmt::{self, Display, Formatter},
    iter, mem,
    ops::Range,
    str::FromStr,
    sync::LazyLock,
  },
  strum::{Display, EnumString, IntoStaticStr},
};

#[cfg(feature = "server")]
use langue_lsp::internal::Probe;

#[cfg(feature = "json")]
use {
  schemars::JsonSchema,
  serde::Serialize,
  std::{collections::BTreeMap, path::Path},
};

#[cfg(feature = "mcp")]
use {
  self::json::{Diagnostics, Formatted, Matches, Span, SyntaxTree},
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
  AstNode, AstPtr, Binding, Bump, Catalogue, Comparison, Coverage, Diagnostic,
  DisplayDiagnostic, DisplayTree, Edit, Fix, Highlight, Kind, Label, Language,
  Lexeme, Lint, Match, Origin, Parse, Placement, Point, PointKind, Position,
  Reducer, Rewrite, RewriteError, RuleSummary, Sampler, Search, Segment,
  Severity, Splice, State, Summary, Syntax, SyntaxEditor, SyntaxElement,
  SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken, Tag, TokenSummary,
  Visibility, check, check_and_compile,
};

pub use langue_codegen::{Artifact, Backend, Editor, build};

pub use langue_fmt::format;

pub use langue_semantics::{
  Analysis, CheckContext, Checker, Checks, Definition, Hooks, Resolution,
  Semantics, hygiene,
};

pub use self::{
  case::Case,
  failure::Failure,
  fixture::Fixture,
  markdown::{Input, Markdown},
};

mod assertions;
mod case;
mod failure;
mod fixture;
mod header;
mod inspector;
#[cfg(feature = "json")]
pub mod json;
mod markdown;
mod marker;
#[cfg(feature = "mcp")]
mod mcp_server;
mod section;
