use {super::*, pretty_assertions::assert_eq};

fn call(id: u64, name: &str, arguments: &Value) -> Value {
  json!({
    "id": id,
    "jsonrpc": "2.0",
    "method": "tools/call",
    "params": { "arguments": arguments, "name": name },
  })
}

fn serve(tempdir: &TempDir, calls: Vec<Value>) -> Vec<Value> {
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
  ]
  .into_iter()
  .chain(calls);

  let mut child = Command::new(env!("CARGO_BIN_EXE_langue"))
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

  responses
}

#[test]
fn mcp() {
  let tempdir = TempDir::new().unwrap();
  let grammar = indoc! {"
    grammar foo;
    kind bar: hoisted;
    token baz = /[a-z]+/;
    trivia space = / +/;
    Qux = ('let' baz @def(bar) | 'use' baz @ref(bar))*;
  "};

  fs::write(tempdir.path().join("foo.langue"), grammar).unwrap();

  fs::write(
    tempdir.path().join("foo.messages"),
    "> let\nexpected a name\n",
  )
  .unwrap();

  let responses = serve(
    &tempdir,
    vec![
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
      call(
        10,
        "grep",
        &json!({ "pattern": "$$$p use $x", "text": "let b use a" }),
      ),
      call(
        11,
        "rewrite",
        &json!({ "pattern": "use $x", "replacement": "let $x", "text": "use a" }),
      ),
      call(
        12,
        "reduce",
        &json!({ "message": "undefined bar `b`", "text": "let a use a use b" }),
      ),
      call(
        13,
        "decode",
        &json!({ "text": "let a u", "tokens": ["se", "se b", "x"] }),
      ),
      call(
        14,
        "diff",
        &json!({ "new": "let  b use b", "old": "let a use a" }),
      ),
      call(
        15,
        "merge",
        &json!({ "base": "let a\n", "ours": "let b\n", "theirs": "let a\nuse a\n" }),
      ),
    ],
  );

  assert_snapshot!(serde_json::to_string_pretty(&responses).unwrap());
}

#[test]
fn refactor() {
  let tempdir = TempDir::new().unwrap();

  fs::write(
    tempdir.path().join("foo.langue"),
    indoc! {"
      grammar foo;
      kind bar: sequential;
      token baz = /[a-z]+/;
      trivia space = / +/;
      Items = (Let | Use)*;
      Let = 'let' baz @def(bar) '=' Qux;
      Use = 'use' Qux;
      Qux = Add: Qux '+' Qux @prec(1, left) | Name: baz @ref(bar);
    "},
  )
  .unwrap();

  let responses = serve(
    &tempdir,
    vec![
      call(
        1,
        "extract",
        &json!({ "end": 19, "name": "c", "start": 14, "text": "let a = b use a + b" }),
      ),
      call(
        2,
        "extract",
        &json!({ "end": 1, "name": "c", "start": 0, "text": "use a" }),
      ),
      call(
        3,
        "inline",
        &json!({ "offset": 14, "text": "let a = b use a" }),
      ),
      call(4, "inline", &json!({ "offset": 0, "text": "use a" })),
    ],
  );

  assert_eq!(
    responses
      .iter()
      .skip(1)
      .map(|response| response["result"]["content"][0]["text"]
        .as_str()
        .unwrap())
      .collect::<Vec<&str>>(),
    [
      r#"{"text":"let a = b let c = a + b use c"}"#,
      "cannot extract 0..1 into `c`",
      r#"{"text":"use b"}"#,
      "cannot inline at offset 0",
    ],
  );
}

#[test]
fn rewrite_files() {
  let tempdir = TempDir::new().unwrap();

  fs::write(
    tempdir.path().join("foo.langue"),
    indoc! {r#"
      grammar foo;
      kind bar: hoisted @export;
      token name = /[a-z]+/;
      token path = /"[^"]*"/;
      trivia space = /\s+/;
      Items = (Import | Def | Use)*;
      Import = 'import' path @import;
      Def = 'def' name @def(bar);
      Use = 'use' name @ref(bar);
    "#},
  )
  .unwrap();

  let responses = serve(
    &tempdir,
    vec![
      call(
        1,
        "rewrite_files",
        &json!({
          "files": { "b.foo": "def qux\nuse qux", "lib/a.foo": "def baz" },
          "pattern": "use qux",
          "replacement": "use baz",
        }),
      ),
      call(
        2,
        "rewrite_files",
        &json!({
          "files": { "a.foo": "def baz", "b.foo": "import \"a.foo\"\nuse baz" },
          "pattern": "def baz",
          "replacement": "def qux",
        }),
      ),
    ],
  );

  assert_eq!(
    responses
      .iter()
      .skip(1)
      .map(|response| response["result"]["content"][0]["text"]
        .as_str()
        .unwrap())
      .collect::<Vec<&str>>(),
    [
      r#"{"files":{"b.foo":"import \"lib/a.foo\"\ndef qux\nuse baz"}}"#,
      r#"{"diagnostics":[{"code":null,"fixes":[],"help":null,"labels":[],"message":"rewrite leaves `baz` undefined","path":"b.foo","range":{"end":{"column":8,"line":2,"offset":22},"start":{"column":5,"line":2,"offset":19}},"severity":"error"}]}"#,
    ],
  );
}
