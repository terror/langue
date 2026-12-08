use super::*;

pub(crate) struct Session {
  client: Receiver<lsp_server::Message>,
  server: Server,
}

impl Session {
  pub(crate) fn exited(&self) -> bool {
    self.server.phase == Phase::Exited
  }

  pub(crate) fn new(language: Language, hooks: impl Hooks) -> Self {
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
