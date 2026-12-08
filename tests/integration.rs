use {
  executable_path::executable_path,
  indoc::indoc,
  langue::{Failure, Fixture, Language},
  pretty_assertions::assert_eq,
  serde_json::{Value, json},
  std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
    str,
  },
  tempfile::TempDir,
};

struct Test {
  arguments: Vec<&'static str>,
  expected_files: Vec<(&'static str, &'static str)>,
  expected_status: i32,
  expected_stderr: &'static str,
  expected_stdout: &'static str,
  files: Vec<(&'static str, &'static str)>,
  stdin: &'static str,
}

impl Test {
  fn arguments(self, arguments: &[&'static str]) -> Self {
    Self {
      arguments: arguments.to_vec(),
      ..self
    }
  }

  fn expected_files(
    self,
    expected_files: &[(&'static str, &'static str)],
  ) -> Self {
    Self {
      expected_files: expected_files.to_vec(),
      ..self
    }
  }

  fn expected_status(self, expected_status: i32) -> Self {
    Self {
      expected_status,
      ..self
    }
  }

  fn expected_stderr(self, expected_stderr: &'static str) -> Self {
    Self {
      expected_stderr,
      ..self
    }
  }

  fn expected_stdout(self, expected_stdout: &'static str) -> Self {
    Self {
      expected_stdout,
      ..self
    }
  }

  fn file(mut self, path: &'static str, contents: &'static str) -> Self {
    self.files.push((path, contents));
    self
  }

  fn new() -> Self {
    Self {
      arguments: Vec::new(),
      expected_files: Vec::new(),
      expected_status: 0,
      expected_stderr: "",
      expected_stdout: "",
      files: Vec::new(),
      stdin: "",
    }
  }

  #[track_caller]
  fn run(self) {
    let tempdir = TempDir::new().unwrap();

    for (path, contents) in &self.files {
      fs::write(tempdir.path().join(path), contents).unwrap();
    }

    let mut child = Command::new(executable_path("langue"))
      .current_dir(tempdir.path())
      .env_remove("RUST_BACKTRACE")
      .env_remove("RUST_LIB_BACKTRACE")
      .args(self.arguments)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .unwrap();

    child
      .stdin
      .take()
      .unwrap()
      .write_all(self.stdin.as_bytes())
      .unwrap();

    let output = child.wait_with_output().unwrap();

    assert_eq!(
      str::from_utf8(&output.stderr).unwrap(),
      self.expected_stderr
    );
    assert_eq!(
      str::from_utf8(&output.stdout).unwrap(),
      self.expected_stdout
    );
    assert_eq!(output.status.code(), Some(self.expected_status));

    let mut paths = self
      .files
      .iter()
      .chain(&self.expected_files)
      .map(|(path, _)| (*path).to_owned())
      .collect::<Vec<String>>();

    paths.sort();

    paths.dedup();

    assert_eq!(files(tempdir.path(), tempdir.path()), paths);

    for (path, expected) in self.expected_files {
      assert_eq!(
        fs::read_to_string(tempdir.path().join(path)).unwrap(),
        expected,
      );
    }
  }

  fn stdin(self, stdin: &'static str) -> Self {
    Self { stdin, ..self }
  }
}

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

fn scaffold() -> TempDir {
  let tempdir = TempDir::new().unwrap();

  let output = Command::new(executable_path("langue"))
    .args(["new", "foo"])
    .current_dir(tempdir.path())
    .output()
    .unwrap();

  assert!(
    output.status.success(),
    "{}",
    str::from_utf8(&output.stderr).unwrap(),
  );

  assert_eq!(str::from_utf8(&output.stdout).unwrap(), "");

  assert_eq!(
    str::from_utf8(&output.stderr).unwrap(),
    indoc! {"
      Created `foo`.

      Next steps:
        cd foo
        cargo test
        langue test foo.langue tests/foo.test
        langue package vscode foo.langue
    "},
  );

  tempdir
}

#[test]
fn check() {
  Test::new()
    .file("foo.langue", "grammar bar;")
    .arguments(&["check", "foo.langue"])
    .run();
}

#[test]
fn check_ambiguous_grammar() {
  Test::new()
    .file("foo.langue", indoc! {"
      grammar bar;
      Baz = 'qux' 'quux' | 'qux' 'quux';
    "})
    .arguments(&["check", "foo.langue"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error[ambiguous_alternatives]: ambiguous alternatives: both can begin with `'qux' 'quux'`
         ╭─[ foo.langue:2:22 ]
         │
       2 │ Baz = 'qux' 'quux' | 'qux' 'quux';
         │       ──────┬─────   ──────┬─────
         │             ╰────────────────────── conflicting alternative
         │                            │
         │                            ╰─────── ambiguous alternatives: both can begin with `'qux' 'quux'`
         │
         │ Help: merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .run();
}

#[test]
fn check_invalid_grammar() {
  Test::new()
    .file(
      "foo.langue",
      indoc! {"
      grammar bar;
      token baz = qux;
    "},
    )
    .arguments(&["check", "foo.langue"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error[syntax]: expected regex, found `qux`
         ╭─[ foo.langue:2:13 ]
         │
       2 │ token baz = qux;
         │             ─┬─
         │              ╰─── expected regex, found `qux`
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .run();
}

#[test]
fn check_json() {
  Test::new()
    .file("foo.langue", "grammar bar;\nBaz = 'qux' | 'qux';\n")
    .arguments(&["check", "--format", "json", "foo.langue"])
    .expected_status(1)
    .expected_stdout(indoc! {r#"
      {
        "diagnostics": [
          {
            "code": "ambiguous_alternatives",
            "fixes": [],
            "help": "merge the shared beginning into one alternative, such as `a (b | c)` instead of `a b | a c`, or remove one of them",
            "labels": [
              {
                "message": "conflicting alternative",
                "range": {
                  "end": {
                    "column": 12,
                    "line": 2,
                    "offset": 24
                  },
                  "start": {
                    "column": 7,
                    "line": 2,
                    "offset": 19
                  }
                }
              }
            ],
            "message": "ambiguous alternatives: both can begin with `'qux' end of file`",
            "range": {
              "end": {
                "column": 20,
                "line": 2,
                "offset": 32
              },
              "start": {
                "column": 15,
                "line": 2,
                "offset": 27
              }
            },
            "severity": "error"
          }
        ]
      }
    "#})
    .expected_stderr("error: invalid grammar `foo.langue`\n")
    .run();
}

#[test]
fn check_missing_grammar() {
  Test::new()
    .arguments(&["check", "foo.langue"])
    .expected_status(1)
    .expected_stderr(if cfg!(windows) {
      indoc! {"
        error: failed to read grammar `foo.langue`
               └─ The system cannot find the file specified. (os error 2)
      "}
    } else {
      indoc! {"
        error: failed to read grammar `foo.langue`
               └─ No such file or directory (os error 2)
      "}
    })
    .run();
}

#[test]
fn check_warning() {
  Test::new()
    .file(
      "foo.langue",
      indoc! {"
      grammar bar;
      Baz = 'qux';
      Quux = 'corge';
    "},
    )
    .arguments(&["check", "foo.langue"])
    .expected_stderr(indoc! {"
      warning[unused_rule]: unused rule `Quux`
         ╭─[ foo.langue:3:1 ]
         │
       3 │ Quux = 'corge';
         │ ──┬─
         │   ╰─── unused rule `Quux`
      ───╯
    "})
    .run();
}

#[test]
fn format() {
  Test::new()
    .file(
      "foo.langue",
      "grammar foo; token bar = /[a-z]+/; trivia baz = /\\s+/; Qux = bar*;",
    )
    .arguments(&["format", "foo.langue"])
    .stdin("a   b")
    .expected_stdout("a b")
    .run();
}

#[test]
fn format_json() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["format", "--format", "json", "foo.langue"])
    .stdin("baz")
    .expected_stdout(indoc! {r#"
      {
        "diagnostics": [],
        "formatted": "baz"
      }
    "#})
    .run();
}

#[test]
fn format_json_invalid() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["format", "--format", "json", "foo.langue"])
    .stdin("q")
    .expected_status(1)
    .expected_stdout(indoc! {r#"
      {
        "diagnostics": [
          {
            "code": null,
            "fixes": [],
            "help": null,
            "labels": [],
            "message": "expected `'baz'`, found `q`",
            "range": {
              "end": {
                "column": 2,
                "line": 1,
                "offset": 1
              },
              "start": {
                "column": 1,
                "line": 1,
                "offset": 0
              }
            },
            "severity": "error"
          }
        ],
        "formatted": null
      }
    "#})
    .expected_stderr("error: failed to format `<stdin>`\n")
    .run();
}

#[test]
fn format_invalid() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["format", "foo.langue"])
    .stdin("qux")
    .expected_status(1)
    .expected_stderr(indoc! {"
      error: expected `'baz'`, found `q`
         ╭─[ <stdin>:1:1 ]
         │
       1 │ qux
         │ ┬
         │ ╰── expected `'baz'`, found `q`
      ───╯
      error: failed to format `<stdin>`
    "})
    .run();
}

#[test]
fn generate() {
  Test::new()
    .file("foo.langue", "grammar foo; token bar = /b/; Baz = bar;")
    .arguments(&["generate", "rust", "foo.langue"])
    .expected_stdout(indoc! {"
      pub mod token {
        pub const BAR: ::langue::SyntaxKind = ::langue::SyntaxKind(3);
      }

      #[derive(Clone, Debug, Eq, Hash, PartialEq)]
      pub struct Baz(::langue::SyntaxNode);

      impl Baz {
        pub const KIND: ::langue::SyntaxKind = ::langue::SyntaxKind(4);

        #[must_use]
        pub fn bar(&self) -> Option<::langue::SyntaxToken> {
          self
            .0
            .children_with_tokens()
            .filter_map(::langue::SyntaxElement::into_token)
            .find(|token| matches!(token.kind(), ::langue::SyntaxKind(3)))
        }

        #[must_use]
        pub fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
          (node.kind() == Self::KIND).then_some(Self(node))
        }

        #[must_use]
        pub fn syntax(&self) -> &::langue::SyntaxNode {
          &self.0
        }
      }

      impl ::langue::AstNode for Baz {
        fn cast(node: ::langue::SyntaxNode) -> Option<Self> {
          Self::cast(node)
        }

        fn syntax(&self) -> &::langue::SyntaxNode {
          self.syntax()
        }
      }
    "})
    .run();
}

#[test]
fn generate_invalid_grammar() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = Baz: 'baz' | 'qux';")
    .arguments(&["generate", "rust", "foo.langue"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error[export]: cannot generate `Bar`: rule mixes labeled and unlabeled alternatives
         ╭─[ foo.langue:1:14 ]
         │
       1 │ grammar foo; Bar = Baz: 'baz' | 'qux';
         │              ─┬─
         │               ╰─── cannot generate `Bar`: rule mixes labeled and unlabeled alternatives
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .run();
}

#[test]
fn lints() {
  Test::new()
    .arguments(&["lints"])
    .expected_stdout(indoc! {"
      ambiguous_alternatives       error
      ambiguous_repetition         error
      annotation_placement         error
      capitalized_field            warning
      duplicate_definition         error
      duplicate_entry              error
      duplicate_operator           error
      empty_token                  warning
      eof_placement                error
      inconsistent_label_fields    error
      invalid_annotation_arguments error
      invalid_literal              error
      invalid_precedence           error
      lazy_repetition              warning
      left_recursion               error
      member_without_members       warning
      nested_field                 error
      nullable_repetition          error
      placement_without_scope      error
      reserved_name                error
      shadowed_token               warning
      token_order                  warning
      undefined_kind               error
      undefined_mode               error
      undefined_name               error
      unknown_annotation           error
      unproductive_rule            error
      unqualified_member           error
      unused_rule                  warning
    "})
    .run();
}

#[test]
fn mcp() {
  fn result(id: u64, value: &Value, error: bool) -> Value {
    json!({
      "id": id,
      "jsonrpc": "2.0",
      "result": {
        "content": [{ "text": value.to_string(), "type": "text" }],
        "isError": error,
        "structuredContent": value,
      },
    })
  }

  fn call(id: u64, name: &str, arguments: &Value) -> Value {
    json!({
      "id": id,
      "jsonrpc": "2.0",
      "method": "tools/call",
      "params": { "arguments": arguments, "name": name },
    })
  }

  let tempdir = TempDir::new().unwrap();

  let grammar = indoc! {"
    grammar foo;
    kind bar: hoisted;
    token baz = /[a-z]+/;
    trivia space = / +/;
    Qux = ('let' baz @def(bar) | 'use' baz @ref(bar))*;
  "};

  fs::write(tempdir.path().join("foo.langue"), grammar).unwrap();

  let requests = [
    json!({
      "id": 0,
      "jsonrpc": "2.0",
      "method": "initialize",
      "params": {
        "capabilities": {},
        "clientInfo": { "name": "foo", "version": "0.0.0" },
        "protocolVersion": "2025-06-18",
      },
    }),
    json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    call(1, "check", &json!({ "text": "use a" })),
    call(2, "complete_at", &json!({ "offset": 6, "text": "let a " })),
    call(3, "describe_language", &json!({})),
    call(4, "format", &json!({ "text": "let  a" })),
    call(5, "format", &json!({ "text": "let" })),
    call(6, "parse", &json!({ "text": "let a" })),
    call(
      7,
      "resolve",
      &json!({ "offset": 10, "text": "let a use a" }),
    ),
    call(8, "resolve", &json!({ "offset": 3, "text": "let a" })),
    call(9, "sample", &json!({ "depth": 0, "seed": 0 })),
  ];

  let mut child = Command::new(executable_path("langue"))
    .current_dir(tempdir.path())
    .args(["mcp", "foo.langue"])
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();

  let mut stdin = child.stdin.take().unwrap();

  for request in requests {
    writeln!(stdin, "{request}").unwrap();
  }

  drop(stdin);

  let output = child.wait_with_output().unwrap();

  assert_eq!(str::from_utf8(&output.stderr).unwrap(), "");

  let mut responses = str::from_utf8(&output.stdout)
    .unwrap()
    .lines()
    .map(|line| serde_json::from_str::<Value>(line).unwrap())
    .collect::<Vec<Value>>();

  responses.sort_by_key(|response| response["id"].as_u64());

  assert_eq!(
    responses,
    [
      json!({
        "id": 0,
        "jsonrpc": "2.0",
        "result": {
          "capabilities": { "tools": {} },
          "protocolVersion": "2025-06-18",
          "serverInfo": { "name": "langue", "version": "0.0.0" },
        },
      }),
      result(
        1,
        &json!({
          "diagnostics": [{
            "message": "undefined bar `a`",
            "range": { "end": 5, "start": 4 },
            "severity": "error",
          }],
        }),
        false,
      ),
      result(
        2,
        &json!({ "names": ["a"], "tokens": ["'let'", "'use'"] }),
        false,
      ),
      result(
        3,
        &json!({
          "entry": "Qux",
          "grammar": grammar,
          "kinds": ["bar"],
          "literals": ["let", "use"],
          "name": "foo",
          "rules": [{ "labels": [], "name": "Qux" }],
          "tokens": [
            { "name": "baz", "pattern": "[a-z]+", "trivia": false },
            { "name": "space", "pattern": " +", "trivia": true },
          ],
        }),
        false,
      ),
      result(4, &json!({ "text": "let a" }), false),
      result(
        5,
        &json!({
          "diagnostics": [{
            "message": "expected `baz`, found end of file",
            "range": { "end": 3, "start": 3 },
            "severity": "error",
          }],
        }),
        true,
      ),
      result(
        6,
        &json!({
          "diagnostics": [],
          "tree": {
            "children": [{
              "children": [
                {
                  "kind": "'let'",
                  "range": { "end": 3, "start": 0 },
                  "text": "let",
                },
                {
                  "kind": "space",
                  "range": { "end": 4, "start": 3 },
                  "text": " ",
                },
                {
                  "kind": "baz",
                  "range": { "end": 5, "start": 4 },
                  "text": "a",
                },
              ],
              "kind": "Qux",
              "range": { "end": 5, "start": 0 },
            }],
            "kind": "ROOT",
            "range": { "end": 5, "start": 0 },
          },
        }),
        false,
      ),
      result(
        7,
        &json!({
          "definition": {
            "kind": "bar",
            "name": "a",
            "range": { "end": 5, "start": 4 },
          },
          "references": [{ "end": 11, "start": 10 }],
        }),
        false,
      ),
      json!({
        "id": 8,
        "jsonrpc": "2.0",
        "result": {
          "content": [{
            "text": "no definition found at offset 3",
            "type": "text",
          }],
          "isError": true,
        },
      }),
      result(9, &json!({ "samples": [""] }), false),
    ],
  );
}

#[test]
fn parse() {
  Test::new()
    .file(
      "foo.langue",
      indoc! {"
      grammar foo;
      token bar = /[a-z]+/;
      Baz = bar;
    "},
    )
    .file("qux", "qux")
    .arguments(&["parse", "foo.langue", "qux"])
    .expected_stdout(indoc! {r#"
      ROOT@0..3
        Baz@0..3
          bar@0..3 "qux"
    "#})
    .run();
}

#[test]
fn parse_invalid_grammar() {
  Test::new()
    .file(
      "foo.langue",
      indoc! {"
      grammar foo;
      Bar = baz;
    "},
    )
    .arguments(&["parse", "foo.langue"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error[undefined_name]: undefined rule or token `baz`
         ╭─[ foo.langue:2:7 ]
         │
       2 │ Bar = baz;
         │       ─┬─
         │        ╰─── undefined rule or token `baz`
         │
         │ Help: define a rule, such as `baz = 'foo';`, or a token, such as `token baz = /foo/;`
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .run();
}

#[test]
fn parse_syntax_error() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["parse", "foo.langue"])
    .stdin("qux")
    .expected_status(1)
    .expected_stdout(indoc! {"
      ROOT@0..3
        Bar@0..0
        ERROR@0..3
          ERROR_TOKEN@0..1 \"q\"
          ERROR_TOKEN@1..2 \"u\"
          ERROR_TOKEN@2..3 \"x\"
      error@0..1: expected `'baz'`, found `q`
    "})
    .expected_stderr(indoc! {"
      error: expected `'baz'`, found `q`
         ╭─[ <stdin>:1:1 ]
         │
       1 │ qux
         │ ┬
         │ ╰── expected `'baz'`, found `q`
      ───╯
      error: failed to parse `<stdin>`
    "})
    .run();
}

#[test]
fn parse_json() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["parse", "--format", "json", "foo.langue"])
    .stdin("q")
    .expected_status(1)
    .expected_stdout(indoc! {r#"
      {
        "diagnostics": [
          {
            "code": null,
            "fixes": [],
            "help": null,
            "labels": [],
            "message": "expected `'baz'`, found `q`",
            "range": {
              "end": {
                "column": 2,
                "line": 1,
                "offset": 1
              },
              "start": {
                "column": 1,
                "line": 1,
                "offset": 0
              }
            },
            "severity": "error"
          }
        ],
        "tree": {
          "children": [
            {
              "children": [],
              "kind": "Bar",
              "range": {
                "end": 0,
                "start": 0
              }
            },
            {
              "children": [
                {
                  "kind": "ERROR_TOKEN",
                  "range": {
                    "end": 1,
                    "start": 0
                  },
                  "text": "q"
                }
              ],
              "kind": "ERROR",
              "range": {
                "end": 1,
                "start": 0
              }
            }
          ],
          "kind": "ROOT",
          "range": {
            "end": 1,
            "start": 0
          }
        }
      }
    "#})
    .expected_stderr("error: failed to parse `<stdin>`\n")
    .run();
}

#[test]
fn parse_stdin() {
  Test::new()
    .file(
      "foo.langue",
      indoc! {"
      grammar foo;
      token bar = /[a-z]+/;
      Baz = bar;
    "},
    )
    .arguments(&["parse", "foo.langue"])
    .stdin("qux")
    .expected_stdout(indoc! {r#"
      ROOT@0..3
        Baz@0..3
          bar@0..3 "qux"
    "#})
    .run();
}

#[test]
fn sample() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["sample", "foo.langue", "--count", "2", "--seed", "0"])
    .expected_stdout("baz\nbaz\n")
    .run();
}

#[test]
fn sample_unsatisfiable() {
  Test::new()
    .file(
      "foo.langue",
      "grammar foo; token bar = /a+/; Baz = bar bar;",
    )
    .arguments(&["sample", "foo.langue"])
    .expected_status(1)
    .expected_stderr(
      "error: failed to generate a valid sample from `foo.langue`\n",
    )
    .run();
}

#[test]
fn serve_invalid_grammar() {
  Test::new()
    .file(
      "foo.langue",
      indoc! {"
      grammar foo;
      Bar = baz;
    "},
    )
    .arguments(&["serve", "foo.langue"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error[undefined_name]: undefined rule or token `baz`
         ╭─[ foo.langue:2:7 ]
         │
       2 │ Bar = baz;
         │       ─┬─
         │        ╰─── undefined rule or token `baz`
         │
         │ Help: define a rule, such as `baz = 'foo';`, or a token, such as `token baz = /foo/;`
      ───╯
      error: invalid grammar `foo.langue`
    "})
    .run();
}

#[test]
fn generate_multiple() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["generate", "tree-sitter", "foo.langue"])
    .expected_status(1)
    .expected_stderr(
      "error: `tree-sitter` generates multiple files, pass `--output`\n",
    )
    .run();
}

#[test]
fn generate_output() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["generate", "tree-sitter", "foo.langue", "--output", "qux"])
    .expected_files(&[
      (
        "qux/grammar.js",
        indoc! {"
          module.exports = grammar({
            name: 'foo',

            extras: $ => [
            ],

            rules: {
              source_file: $ => $.Bar,

              Bar: $ => prec(0, 'baz'),
            },
          });
        "},
      ),
      ("qux/queries/folds.scm", ""),
      ("qux/queries/highlights.scm", "\"baz\" @keyword\n"),
      ("qux/queries/locals.scm", ""),
      ("qux/queries/tags.scm", ""),
      (
        "qux/tree-sitter.json",
        indoc! {r#"
          {
            "$schema": "https://tree-sitter.github.io/tree-sitter/assets/schemas/config.schema.json",
            "grammars": [
              {
                "name": "foo",
                "scope": "source.foo",
                "file-types": [
                  "foo"
                ],
                "injection-regex": "^foo$",
                "highlights": "queries/highlights.scm",
                "locals": "queries/locals.scm",
                "tags": "queries/tags.scm"
              }
            ],
            "metadata": {
              "version": "0.1.0"
            }
          }
        "#},
      ),
    ])
    .run();
}

#[test]
fn package() {
  Test::new()
    .file("foo.langue", "grammar foo; Bar = 'baz';")
    .arguments(&["package", "vscode", "foo.langue"])
    .expected_files(&[
      (
        "vscode-foo/extension.js",
        indoc! {"
          const { LanguageClient } = require('vscode-languageclient/node');

          let client;

          exports.activate = (context) => {
            client = new LanguageClient(
              'foo',
              'foo',
              {
                command: 'langue',
                args: ['serve', context.asAbsolutePath('foo.langue')],
              },
              { documentSelector: [{ language: 'foo' }] },
            );

            return client.start();
          };

          exports.deactivate = () => client?.stop();
        "},
      ),
      ("vscode-foo/foo.langue", "grammar foo; Bar = 'baz';"),
      (
        "vscode-foo/language-configuration.json",
        indoc! {r#"
          {
            "autoClosingPairs": [],
            "brackets": [],
            "comments": {},
            "surroundingPairs": []
          }
        "#},
      ),
      (
        "vscode-foo/package.json",
        indoc! {r#"
          {
            "activationEvents": [
              "onLanguage:foo"
            ],
            "contributes": {
              "grammars": [
                {
                  "language": "foo",
                  "path": "./syntaxes/foo.tmLanguage.json",
                  "scopeName": "source.foo"
                }
              ],
              "languages": [
                {
                  "configuration": "./language-configuration.json",
                  "extensions": [
                    ".foo"
                  ],
                  "id": "foo"
                }
              ]
            },
            "dependencies": {
              "vscode-languageclient": "^9.0.1"
            },
            "displayName": "foo",
            "engines": {
              "vscode": "^1.82.0"
            },
            "main": "./extension.js",
            "name": "foo",
            "publisher": "langue",
            "version": "0.0.0"
          }
        "#},
      ),
      (
        "vscode-foo/syntaxes/foo.tmLanguage.json",
        indoc! {r#"
          {
            "name": "foo",
            "patterns": [
              {
                "match": "\\b(?:baz)\\b",
                "name": "keyword.other.foo"
              }
            ],
            "repository": {},
            "scopeName": "source.foo"
          }
        "#},
      ),
    ])
    .run();
}

#[test]
fn new() {
  let tempdir = scaffold();

  let root = tempdir.path().join("foo");

  assert_eq!(
    files(&root, &root),
    [
      ".github/workflows/ci.yaml",
      ".gitignore",
      "Cargo.toml",
      "build.rs",
      "example.foo",
      "foo.langue",
      "src/lib.rs",
      "src/main.rs",
      "tests/example.rs",
      "tests/fixtures.rs",
      "tests/foo.test",
    ],
  );

  let grammar = fs::read_to_string(root.join("foo.langue")).unwrap();

  assert_eq!(langue::check(&grammar), Vec::new());

  let language = grammar.parse::<Language>().unwrap();

  let example = fs::read_to_string(root.join("example.foo")).unwrap();

  assert_eq!(language.analyze(&example).diagnostics, Vec::new());

  assert_eq!(language.format(&example), Ok(example));

  let fixture = fs::read_to_string(root.join("tests/foo.test"))
    .unwrap()
    .parse::<Fixture>()
    .unwrap();

  for case in fixture.cases {
    assert_eq!(case.run(&language), Vec::<Failure>::new(), "{}", case.name);
  }
}

#[test]
#[ignore = "builds the generated crate"]
fn new_builds() {
  let tempdir = scaffold();

  let root = tempdir.path().join("foo");

  let manifest = root.join("Cargo.toml");

  fs::write(
    &manifest,
    fs::read_to_string(&manifest).unwrap().replace(
      r#"git = "https://github.com/terror/langue""#,
      &format!("path = {:?}", env!("CARGO_MANIFEST_DIR")),
    ),
  )
  .unwrap();

  let cargo = |arguments: &[&str]| {
    let output = Command::new(env!("CARGO"))
      .args(arguments)
      .current_dir(&root)
      .env("CARGO_TARGET_DIR", tempdir.path().join("target"))
      .output()
      .unwrap();

    assert!(
      output.status.success(),
      "{}",
      str::from_utf8(&output.stderr).unwrap(),
    );

    String::from_utf8(output.stdout).unwrap()
  };

  cargo(&["test", "--offline"]);

  assert_eq!(
    cargo(&["run", "--offline", "--quiet", "--", "example.foo"]),
    "x\ny\n",
  );
}

#[test]
fn new_existing() {
  Test::new()
    .file("foo", "")
    .arguments(&["new", "foo"])
    .expected_status(1)
    .expected_stderr(if cfg!(windows) {
      indoc! {"
        error: failed to create directory `foo`
               └─ Cannot create a file when that file already exists. (os error 183)
      "}
    } else {
      indoc! {"
        error: failed to create directory `foo`
               └─ File exists (os error 17)
      "}
    })
    .run();
}

#[test]
fn new_invalid_name() {
  Test::new()
    .arguments(&["new", "Foo"])
    .expected_status(1)
    .expected_stderr(
      "error: invalid project name `Foo`, names must be lowercase letters, digits and underscores, starting with a letter\n",
    )
    .run();
}

#[test]
fn test() {
  Test::new()
    .file(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .file("qux.test", "=== qux\nquux\n")
    .arguments(&["test", "foo.langue", "qux.test"])
    .run();
}

#[test]
fn test_bless() {
  Test::new()
    .file(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .file("qux.test", "=== qux\nquux\n\n--- format\ncorge\n")
    .arguments(&["test", "--bless", "foo.langue", "qux.test"])
    .expected_files(&[("qux.test", "=== qux\nquux\n\n--- format\nquux\n")])
    .run();
}

#[test]
fn test_failure() {
  Test::new()
    .file(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .file("qux.test", "=== qux\nquux\n--- format\ncorge\n")
    .arguments(&["test", "foo.langue", "qux.test"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error: case `qux` in `qux.test`: format output does not match
      --- expected
      +++ actual
      @@ -1 +1 @@
      -corge
      +quux

      error: 1 of 1 test cases failed
    "})
    .run();
}

#[test]
fn test_invalid_fixture() {
  Test::new()
    .file(
      "foo.langue",
      r"grammar foo; token bar = /[a-z]+/; trivia baz = /\s+/; Qux = bar;",
    )
    .file("qux.test", "qux\n")
    .arguments(&["test", "foo.langue", "qux.test"])
    .expected_status(1)
    .expected_stderr(indoc! {"
      error: expected `=== <name>`
         ╭─[ qux.test:1:1 ]
         │
       1 │ qux
         │ ─┬─
         │  ╰─── expected `=== <name>`
      ───╯
      error: invalid fixture `qux.test`
    "})
    .run();
}
