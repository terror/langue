use {
  self::{
    definition::Definition, index::Index, indexer::Indexer, lookup::Lookup,
    reference::Reference, scope::Scope,
  },
  langue_syntax::{
    AstNode, Diagnostic, Edit, Highlight, Language, Parse, SyntaxElement,
    SyntaxKind, SyntaxNode, SyntaxToken, Tag, check,
    internal::{Binding, Kind, Placement, RangeExt, Visibility},
  },
  rowan::{NodeOrToken, WalkEvent},
  std::{
    collections::{HashMap, HashSet},
    iter,
    ops::Range,
  },
};

pub use self::{
  analysis::Analysis, check_context::CheckContext, checker::Checker,
  checks::Checks, hooks::Hooks,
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
mod index;
mod indexer;
mod lookup;
mod occurrence;
mod reference;
mod scope;
