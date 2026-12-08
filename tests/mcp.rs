use {super::*, pretty_assertions::assert_eq};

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
