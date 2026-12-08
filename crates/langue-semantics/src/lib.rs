use {
  self::{
    definition::Definition, index::Index, indexer::Indexer, lookup::Lookup,
    range_ext::RangeExt, reference::Reference, scope::Scope,
  },
  langue_syntax::{
    AstNode, Binding, Diagnostic, Edit, Highlight, Kind, Language, Parse,
    Placement, Rewrite, SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken,
    Tag, Visibility, check,
  },
  rowan::{NodeOrToken, WalkEvent},
  rustc_hash::{FxHashMap, FxHashSet},
  std::{cmp::Reverse, collections::HashSet, iter, ops::Range},
};

pub use self::{
  analysis::Analysis, check_context::CheckContext, checker::Checker,
  checks::Checks, hooks::Hooks, hygiene::hygiene,
};

#[doc(hidden)]
pub mod internal {
  pub use crate::{
    definition::Definition, index::Index, indexer::Indexer, lookup::Lookup,
    occurrence::Occurrence, reference::Reference, scope::Scope,
  };
}

mod analysis;
mod check_context;
mod checker;
mod checks;
mod definition;
mod hooks;
mod hygiene;
mod index;
mod indexer;
mod lookup;
mod occurrence;
mod range_ext;
mod reference;
mod scope;
