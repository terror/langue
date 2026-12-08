use {
  self::{
    bless::assert_file,
    example::{EXAMPLES, Example},
    test::Test,
  },
  hegel::{TestCase, generators},
  indoc::{formatdoc, indoc},
  insta::assert_snapshot,
  langue::{
    Analysis, Artifact, AstNode, AstPtr, Backend, Checks, Decoder, Diagnostic,
    Differ, Edit, Editor, Failure, FileId, Fixture, Hooks, Language, Markdown,
    Merge, Merger, Parse, Reducer, Resolution, Sampler, Semantics, Severity,
    SyntaxEditor, SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken,
    Viability, Vocabulary, format,
  },
  langue_lsp::Session,
  langue_semantics::internal::{Index, Project},
  pretty_assertions::{Comparison, StrComparison},
  regex::Regex,
  rowan::{NodeOrToken, WalkEvent},
  serde_json::{Value, json},
  std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Debug,
    fs,
    io::Write,
    iter,
    ops::Range,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    str,
    sync::LazyLock,
    thread,
    time::{Duration, Instant},
  },
  strum::IntoEnumIterator,
  tempfile::TempDir,
};

mod accessors;
mod analyze;
mod backends;
mod bless;
mod check;
mod decode;
mod decoding;
mod diff;
mod differential;
mod docs;
mod errors;
mod evals;
mod example;
mod examples;
mod format;
mod generate;
mod grep;
mod incremental;
mod injection;
mod injections;
mod lints;
mod markdown;
mod mcp;
mod merge;
mod new;
mod package;
mod parse;
mod project;
mod properties;
mod rebuild;
mod reduce;
mod refactor;
mod rewrite;
mod roundtrip;
mod sample;
mod semver;
mod serve;
mod skills;
mod subcommand_test;
mod test;
mod tour;
mod viability;

fn files(root: &Path, directory: &Path) -> Vec<String> {
  let mut paths = Vec::new();

  for entry in fs::read_dir(directory).unwrap() {
    let path = entry.unwrap().path();

    if path.is_dir() {
      paths.extend(files(root, &path));
    } else {
      paths.push(
        path
          .strip_prefix(root)
          .unwrap()
          .components()
          .map(|component| component.as_os_str().to_str().unwrap())
          .collect::<Vec<&str>>()
          .join("/"),
      );
    }
  }

  paths.sort();

  paths
}
