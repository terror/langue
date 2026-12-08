use {
  self::{
    backend::{
      LanguageConfiguration, TextmateGrammar, TreeSitterGrammar,
      TreeSitterHighlights,
    },
    compilation::{Compilation, CompileResult},
    vscode_extension::VscodeExtension,
    zed_extension::ZedExtension,
  },
  indoc::formatdoc,
  langue_syntax::{
    Diagnostic, Language, SyntaxKind,
    internal::{
      Action, Alternative, AnnotationKind, AnnotationsExt, Context, Directive,
      Expression, Fixity, Grammar, HirExt, Inlined, Lookahead, Parser, Pattern,
      Rule, Sequences, StandardHighlight, TerminalId, TokenDeclaration,
      TokenKind, TokenRegex, quote,
    },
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
mod zed_extension;
