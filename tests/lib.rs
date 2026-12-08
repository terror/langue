use {
  self::{
    bless::{assert_absent, assert_directory, assert_file},
    example::{EXAMPLES, Example},
    test::Test,
  },
  hegel::{TestCase, generators},
  indoc::indoc,
  langue::{
    Analysis, Artifact, Backend, Checks, Diagnostic, Edit, Failure, Fixture,
    Hooks, Language, Sampler, Severity, SyntaxNode,
  },
  pretty_assertions::{Comparison, StrComparison},
  regex::Regex,
  rowan::NodeOrToken,
  serde_json::{Value, json},
  std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Debug,
    fs,
    io::Write,
    iter,
    path::Path,
    process::{Command, Stdio},
    str,
    sync::LazyLock,
  },
  strum::IntoEnumIterator,
  tempfile::TempDir,
};

mod accessors;
mod backends;
mod bless;
mod check;
mod docs;
mod evals;
mod example;
mod examples;
mod format;
mod generate;
mod lints;
mod mcp;
mod new;
mod package;
mod parse;
mod properties;
mod sample;
mod serve;
mod skills;
mod subcommand_test;
mod test;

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
