use {
  self::{
    bound_tokens::BoundTokens, definition_data::DefinitionData, draft::Draft,
    file::File, import::Import, index::Index, indexer::Indexer, lookup::Lookup,
    project::Project, range_ext::RangeExt, reference::Reference, scope::Scope,
    shape::Shape, template::Template,
  },
  langue_syntax::{
    AstNode, Binding, Bundle, Change, Diagnostic, Differ, Edit, FileId,
    Highlight, Kind, Language, Merge, Merger, Parse, Placement, Rewrite,
    RewriteError, Search, SyntaxEditor, SyntaxElement, SyntaxKind, SyntaxNode,
    SyntaxToken, Tag, Visibility, check,
  },
  rowan::{
    GreenNodeData, GreenTokenData, NodeOrToken, TextRange, TextSize, WalkEvent,
  },
  rustc_hash::{FxHashMap, FxHashSet},
  slot::Slot,
  std::{
    borrow::Cow,
    cell::OnceCell,
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, HashSet},
    fmt::{self, Debug, Formatter},
    iter::{self, Peekable},
    mem,
    ops::Range,
    path::Path,
    ptr, slice,
  },
};

pub use self::{
  analysis::Analysis,
  check_context::CheckContext,
  checker::Checker,
  checks::Checks,
  definition::Definition,
  diff::diff,
  hooks::Hooks,
  hygiene::hygiene,
  merge::merge,
  project_rewrite::{ProjectRewriteError, rewrite_project},
  relocation::relocate,
  resolution::Resolution,
  semantics::Semantics,
};

#[doc(hidden)]
pub mod internal {
  pub use crate::{
    definition_data::DefinitionData, import::Import, index::Index,
    indexer::Indexer, lookup::Lookup, occurrence::Occurrence, project::Project,
    reference::Reference, scope::Scope,
  };
}

mod analysis;
mod bound_tokens;
mod check_context;
mod checker;
mod checks;
mod definition;
mod definition_data;
mod diff;
mod draft;
mod file;
mod hooks;
mod hygiene;
mod import;
mod index;
mod indexer;
mod lookup;
mod merge;
mod occurrence;
mod project;
mod project_rewrite;
mod range_ext;
mod reference;
mod relocation;
mod resolution;
mod scope;
mod semantics;
mod shape;
mod slot;
mod template;
