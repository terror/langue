use super::*;

pub struct Session {
  client: Receiver<lsp_server::Message>,
  server: Server,
}

impl Session {
  #[must_use]
  pub fn diagnostics(&self, uri: &str) -> Option<(String, Vec<Diagnostic>)> {
    let entry = self
      .server
      .workspace
      .entry(&lsp_types::Url::parse(uri).ok()?)?;

    Some((entry.document.text(), entry.diagnostics.to_vec()))
  }

  pub(crate) fn exited(&self) -> bool {
    self.server.phase == Phase::Exited
  }

  pub fn handle(&mut self, message: &str) -> Vec<String> {
    let Ok(message) = serde_json::from_str::<lsp_server::Message>(message)
    else {
      return Vec::new();
    };

    self
      .process(message)
      .into_iter()
      .filter_map(|message| {
        let text = serde_json::to_string(&message).ok()?;
        let text = text.strip_suffix('}')?;
        Some(format!(r#"{text},"jsonrpc":"2.0"}}"#))
      })
      .collect()
  }

  #[must_use]
  pub fn highlights(&self, uri: &str) -> Option<(String, Vec<Highlight>)> {
    let uri = Workspace::normalize(&lsp_types::Url::parse(uri).ok()?);

    let workspace = &self.server.workspace;

    let document = &workspace.entry(&uri)?.document;

    Some((
      document.text(),
      document.highlights(&self.server.language, &uri, workspace.exports()),
    ))
  }

  #[must_use]
  pub fn new(language: Language, hooks: impl Hooks) -> Self {
    let (sender, client) = crossbeam_channel::unbounded();

    Self {
      client,
      server: Server::with_pool(sender, language, hooks, Pool::inline()),
    }
  }

  pub(crate) fn process(
    &mut self,
    message: lsp_server::Message,
  ) -> Vec<lsp_server::Message> {
    self.server.handle(Event::from(message));

    while let Ok(response) = self.server.pool.receiver().try_recv() {
      self.server.handle(Event::Task(response));
    }

    self.client.try_iter().collect()
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    pretty_assertions::assert_eq,
    serde_json::{Value, json},
  };

  #[test]
  fn diagnostics() {
    let mut session = Session::new(
      "
        grammar foo;
        kind bar: hoisted;
        token name = /[a-z]+/;
        trivia space = /\\s+/;
        Items = Use*;
        Use = 'use' name @ref(bar);
      "
      .parse::<Language>()
      .unwrap(),
      (),
    );

    for message in [
      json!({"id": 0, "method": "initialize", "params": {"capabilities": {}}}),
      json!({"method": "initialized", "params": {}}),
      json!({
        "method": "textDocument/didOpen",
        "params": {
          "textDocument": {
            "languageId": "foo",
            "text": "use a",
            "uri": "file:///foo",
            "version": 1,
          },
        },
      }),
    ] {
      session.handle(&message.to_string());
    }

    assert_eq!(session.diagnostics("file:///bar"), None);

    assert_eq!(
      session.diagnostics("file:///foo"),
      Some((
        "use a".into(),
        vec![Diagnostic::new("undefined bar `a`", 4..5).code("undefined_name"),],
      )),
    );
  }

  #[test]
  fn highlights() {
    let mut session = Session::new(
      "
        grammar foo;
        kind bar: hoisted @export;
        token name = /[a-z]+/;
        trivia space = /\\s+/;
        Items = (Def | Use)*;
        Def = 'def' name @def(bar);
        Use = 'use' name @ref(bar);
      "
      .parse::<Language>()
      .unwrap(),
      (),
    );

    for message in [
      json!({"id": 0, "method": "initialize", "params": {"capabilities": {}}}),
      json!({"method": "initialized", "params": {}}),
      json!({
        "method": "textDocument/didOpen",
        "params": {
          "textDocument": {
            "languageId": "foo",
            "text": "def a",
            "uri": "file:///foo",
            "version": 1,
          },
        },
      }),
      json!({
        "method": "textDocument/didOpen",
        "params": {
          "textDocument": {
            "languageId": "foo",
            "text": "use a",
            "uri": "file:///bar",
            "version": 1,
          },
        },
      }),
    ] {
      session.handle(&message.to_string());
    }

    assert_eq!(session.highlights("file:///baz"), None);

    assert_eq!(
      session.highlights("file:///bar"),
      Some((
        "use a".into(),
        vec![
          Highlight {
            name: "keyword".into(),
            range: 0..3,
          },
          Highlight {
            name: "bar".into(),
            range: 4..5,
          },
        ],
      )),
    );
  }

  #[test]
  fn highlights_injection() {
    let mut language = r"
      grammar foo;
      token bar = /<[^>]*>/ @inject(baz);
      Qux = bar;
    "
    .parse::<Language>()
    .unwrap();

    language.embed(
      "baz",
      r"
        grammar baz;
        kind bar: hoisted;
        token name = /[a-z]+/;
        Items = '<' name @def(bar) '>';
      "
      .parse::<Language>()
      .unwrap(),
    );

    let mut session = Session::new(language, ());

    for message in [
      json!({"id": 0, "method": "initialize", "params": {"capabilities": {}}}),
      json!({"method": "initialized", "params": {}}),
      json!({
        "method": "textDocument/didOpen",
        "params": {
          "textDocument": {
            "languageId": "foo",
            "text": "<a>",
            "uri": "file:///foo",
            "version": 1,
          },
        },
      }),
    ] {
      session.handle(&message.to_string());
    }

    assert_eq!(
      session.highlights("file:///foo"),
      Some((
        "<a>".into(),
        vec![
          Highlight {
            name: "operator".into(),
            range: 0..1,
          },
          Highlight {
            name: "bar".into(),
            range: 1..2,
          },
          Highlight {
            name: "operator".into(),
            range: 2..3,
          },
        ],
      )),
    );
  }

  #[test]
  fn handle() {
    let mut session =
      Session::new("grammar foo;".parse::<Language>().unwrap(), ());

    assert_eq!(session.handle("foo"), Vec::<String>::new());

    assert_eq!(
      session.handle(r#"{"id":0,"method":"shutdown"}"#),
      vec![
        r#"{"id":0,"error":{"code":-32002,"message":"Server not initialized"},"jsonrpc":"2.0"}"#,
      ],
    );
  }

  #[test]
  fn process() {
    let language = "
      grammar foo;
      kind bar: hoisted;
      token name = /[a-z]+/;
      trivia space = /\\s+/;
      Items = (Def | Use)*;
      Def = 'def' name @def(bar);
      Use = 'use' name @ref(bar);
    "
    .parse::<Language>()
    .unwrap();

    let capabilities =
      serde_json::to_value(Server::capabilities(&language)).unwrap();

    let mut session = Session::new(language, ());

    let mut case = |message: Value, expected: Vec<Value>| {
      let actual = session
        .process(serde_json::from_value(message).unwrap())
        .into_iter()
        .map(|message| serde_json::to_value(message).unwrap())
        .collect::<Vec<Value>>();

      assert_eq!(actual, expected);
    };

    case(
      json!({"id": 0, "method": "initialize", "params": {"capabilities": {}}}),
      vec![json!({
        "id": 0,
        "result": {
          "capabilities": capabilities,
          "serverInfo": {
            "name": "langue",
            "version": env!("CARGO_PKG_VERSION"),
          },
        },
      })],
    );

    case(json!({"method": "initialized", "params": {}}), Vec::new());

    case(
      json!({
        "method": "textDocument/didOpen",
        "params": {
          "textDocument": {
            "languageId": "foo",
            "text": "def a use a",
            "uri": "file:///foo",
            "version": 1,
          },
        },
      }),
      vec![json!({
        "method": "textDocument/publishDiagnostics",
        "params": {"diagnostics": [], "uri": "file:///foo", "version": 1},
      })],
    );

    case(
      json!({
        "id": 1,
        "method": "textDocument/definition",
        "params": {
          "position": {"character": 10, "line": 0},
          "textDocument": {"uri": "file:///foo"},
        },
      }),
      vec![json!({
        "id": 1,
        "result": {
          "range": {
            "end": {"character": 5, "line": 0},
            "start": {"character": 4, "line": 0},
          },
          "uri": "file:///foo",
        },
      })],
    );

    case(
      json!({"id": 2, "method": "shutdown"}),
      vec![json!({"id": 2, "result": null})],
    );

    case(json!({"method": "exit"}), Vec::new());

    assert!(session.exited());
  }
}
