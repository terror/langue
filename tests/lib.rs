use {
  self::{
    example::{EXAMPLES, Example},
    test::Test,
  },
  hegel::{TestCase, generators},
  indoc::indoc,
  langue::{
    Artifact, Backend, Checks, Diagnostic, Edit, Failure, Fixture, Hooks,
    Language, Sampler, SyntaxNode,
  },
  pretty_assertions::{Comparison, StrComparison},
  regex::Regex,
  rowan::NodeOrToken,
  serde_json::{Value, json},
  std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Debug,
    fs,
    io::Write,
    iter,
    path::Path,
    process::{Command, Stdio},
    str,
    sync::LazyLock,
  },
  tempfile::TempDir,
};

mod accessors;
mod check;
mod docs;
mod evals;
mod example;
mod examples;
mod format;
mod gbnf;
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
mod textmate;
mod tree_sitter;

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
