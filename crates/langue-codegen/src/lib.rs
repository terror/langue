use {
  self::{
    backend::{LanguageConfiguration, TextmateGrammar},
    compilation::{Compilation, CompileResult},
    vscode_extension::VscodeExtension,
  },
  indoc::formatdoc,
  langue_syntax::{
    Action, Alternative, AnnotationKind, AnnotationsExt, Context, Diagnostic,
    Directive, Expression, Fixity, Grammar, HirExt, Inlined, Language,
    Lookahead, Parser, Pattern, Rule, Sequences, StandardHighlight, SyntaxKind,
    TerminalId, TokenDeclaration, TokenKind, TokenRegex, quote,
  },
  regex_syntax::{
    hir,
    hir::literal::{ExtractKind, Extractor, Literal},
  },
  serde_json::{Map, Value, json},
  std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, HashSet},
    env,
    fmt::{self, Display, Formatter},
    fs, io, iter,
    ops::Range,
    path::{Path, PathBuf},
    ptr,
  },
  strum::{Display, EnumIter, EnumString},
};

pub use self::{
  artifact::Artifact, backend::Backend, build::build, editor::Editor,
};

mod artifact;
mod backend;
mod build;
mod compilation;
mod editor;
mod vscode_extension;
