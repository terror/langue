#![cfg_attr(not(feature = "server"), allow(dead_code))]

use {
  self::{header::Header, marker::Marker, section::Section},
  langue_semantics::{Index, Occurrence},
  langue_syntax::Position,
  rowan::{NodeOrToken, TextSize},
  similar::TextDiff,
  std::{
    collections::{HashMap, HashSet},
    fmt::{self, Display, Formatter},
    ops::Range,
    str::FromStr,
  },
  strum::{Display, EnumString},
};

#[cfg(feature = "mcp")]
use {
  langue_syntax::{Context, Parser, Pattern},
  rmcp::{
    Json, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
  },
  schemars::JsonSchema,
  serde::{Deserialize, Serialize},
  std::{env, io},
};

#[cfg(feature = "mcp")]
pub use self::mcp_server::McpServer;

#[cfg(feature = "server")]
pub use langue_lsp::Server;

pub use langue_syntax::{
  AstNode, Diagnostic, DisplayTree, Edit, Fix, Highlight, Label, Language,
  Lexeme, Lint, Parse, Sampler, Severity, Syntax, SyntaxElement, SyntaxKind,
  SyntaxNode, SyntaxToken, Tag, check, check_and_compile,
};

pub use langue_codegen::{Artifact, Backend, Editor, build};

pub use langue_fmt::format;

pub use langue_semantics::{Analysis, CheckContext, Checker, Checks, Hooks};

pub use self::{case::Case, failure::Failure, fixture::Fixture};

mod case;
mod failure;
mod fixture;
mod header;
mod marker;
#[cfg(feature = "mcp")]
mod mcp_server;
mod section;
