use super::*;

const BAR: &str = indoc! {r"
  grammar bar;
  kind def: hoisted @export;
  kind local: sequential;
  token name = /[a-zé]+/;
  trivia space = /\s+/;
  trivia comment = /#[^\n]*/;
  Items = (Def | Use | Block | Let)*;
  Def = 'def' name @def(def);
  Use = 'use' name @ref(def | local);
  Block @scope = '{' Items '}';
  Let = 'let' name @def(local) ';';
"};

const FOO: &str = indoc! {r"
  grammar foo;
  mode bar @inject(bar);
  token open = /\x60/ @push(bar);
  token close = /\x60/ @mode(bar) @pop;
  token text = /[^\x60]+/ @mode(bar);
  trivia space = /\s+/;
  Items = Block*;
  Block = open text? close;
"};

const HOST: &str = "file:///host";

const NAMES: [&str; 3] = ["a", "zz", "é"];

const PIECES: [&str; 17] = [
  "def a ", "def b ", "use a ", "use b ", "let c; ", "use c ", "{", "}", " ",
  "\n", "\r\n", "\r", "é", "😀", "x", ";", "# 😀\n",
];

const SEPARATORS: [&str; 4] = [" ", "\n", "x", "\x60"];

struct Fixture {
  host: Session,
  legends: [(Vec<String>, Vec<String>); 3],
  plain: Session,
  regions: Vec<Range<usize>>,
  standalone: Session,
  text: String,
}

impl Fixture {
  fn compare(
    &mut self,
    run: usize,
    offset: usize,
    method: &str,
    params: Value,
  ) {
    let host = self.request(Side::Host, run, offset, method, params.clone());

    let standalone =
      self.request(Side::Standalone, run, offset, method, params);

    let mut host = self.normalize(Side::Host, HOST, &host);

    if method == "textDocument/documentHighlight"
      && let Value::Array(highlights) = &mut host
    {
      highlights.retain(|highlight| {
        highlight["range"]
          .as_str()
          .is_some_and(|range| range.starts_with(&format!("{run} ")))
      });
    }

    assert_eq!(
      host,
      self.normalize(Side::Standalone, &Self::uri(run), &standalone),
      "{method}",
    );
  }

  fn diagnostics(&self) {
    let host = self.host.diagnostics(HOST).unwrap().1;

    let plain = self.plain.diagnostics(HOST).unwrap().1;

    let mut actual = Self::difference(host, &plain)
      .into_iter()
      .map(|diagnostic| {
        let run = self.run(&diagnostic.range).unwrap();

        let diagnostic = Self::shift(diagnostic, self.regions[run].start);

        format!("{run} {diagnostic:?}")
      })
      .collect::<Vec<String>>();

    let mut expected = (0..self.regions.len())
      .flat_map(|run| {
        self
          .standalone
          .diagnostics(&Self::uri(run))
          .unwrap()
          .1
          .into_iter()
          .map(move |diagnostic| format!("{run} {diagnostic:?}"))
      })
      .collect::<Vec<String>>();

    actual.sort();
    expected.sort();

    assert_eq!(actual, expected, "diagnostics");
  }

  fn difference<T: PartialEq>(mut items: Vec<T>, removed: &[T]) -> Vec<T> {
    for item in removed {
      if let Some(i) = items.iter().position(|candidate| candidate == item) {
        items.remove(i);
      }
    }

    items
  }

  fn edits(&self, side: Side, result: &Value) -> Vec<String> {
    if result.get("error").is_some() || result.is_null() {
      return vec![result.to_string()];
    }

    let mut edits = result["changes"]
      .as_object()
      .unwrap()
      .iter()
      .flat_map(|(uri, edits)| {
        edits.as_array().unwrap().iter().map(move |edit| {
          format!(
            "{} {}",
            self.locate(side, uri, &edit["range"]),
            edit["newText"]
          )
        })
      })
      .collect::<Vec<String>>();

    edits.sort();

    edits
  }

  fn legend(session: &mut Session) -> (Vec<String>, Vec<String>) {
    let response = Self::send(
      session,
      &json!({"id": 0, "method": "initialize", "params": {"capabilities": {}}}),
    );

    session.handle(&json!({"method": "initialized", "params": {}}).to_string());

    let legend =
      &response["result"]["capabilities"]["semanticTokensProvider"]["legend"];

    let names = |key: &str| {
      legend[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap().to_owned())
        .collect::<Vec<String>>()
    };

    (names("tokenTypes"), names("tokenModifiers"))
  }

  fn locate(&self, side: Side, uri: &str, range: &Value) -> String {
    let (run, text) = match side {
      Side::Host | Side::Plain if uri == HOST => (None, self.text.as_str()),
      Side::Host | Side::Plain => return format!("{uri} {range}"),
      Side::Standalone => {
        let run = uri
          .strip_prefix("file:///")
          .unwrap()
          .parse::<usize>()
          .unwrap();
        (Some(run), &self.text[self.regions[run].clone()])
      }
    };

    let range = offset(text, &range["start"])..offset(text, &range["end"]);

    if let Some(run) = run {
      return format!("{run} {range:?}");
    }

    let Some(run) = self.run(&range) else {
      return format!("host {range:?}");
    };

    let start = self.regions[run].start;

    let range = range.start - start..range.end - start;

    format!("{run} {range:?}")
  }

  fn new(
    tc: &TestCase,
    host: &str,
    embedded: &'static str,
    language: &str,
  ) -> Option<Self> {
    let embedded_language = || language.parse::<Language>().unwrap();

    let host_language = || {
      let mut host = host.parse::<Language>().unwrap();
      host.embed(embedded, embedded_language());
      host
    };

    let language = host_language();

    let text = Self::text(tc, &language, embedded, &embedded_language())?;

    tc.note(&format!("{text:?}"));

    let regions = language
      .injections(&language.parse(&text))
      .into_iter()
      .filter(|injection| injection.language == embedded)
      .map(|injection| injection.range)
      .filter(|range| !range.is_empty())
      .collect::<Vec<Range<usize>>>();

    if regions.is_empty() {
      return None;
    }

    let mut plain = Session::new(host.parse::<Language>().unwrap(), ());
    let mut host = Session::new(language, ());
    let mut standalone = Session::new(embedded_language(), ());

    let legends = [
      Self::legend(&mut host),
      Self::legend(&mut plain),
      Self::legend(&mut standalone),
    ];

    Self::open(&mut host, HOST, &text);
    Self::open(&mut plain, HOST, &text);

    for (run, region) in regions.iter().enumerate() {
      Self::open(&mut standalone, &Self::uri(run), &text[region.clone()]);
    }

    Some(Self {
      host,
      legends,
      plain,
      regions,
      standalone,
      text,
    })
  }

  fn normalize(&self, side: Side, uri: &str, value: &Value) -> Value {
    match value {
      Value::Array(values) => {
        let mut values = values
          .iter()
          .map(|value| self.normalize(side, uri, value))
          .collect::<Vec<Value>>();

        values.sort_by_key(ToString::to_string);

        Value::Array(values)
      }
      Value::Object(object)
        if object.contains_key("start") && object.contains_key("end") =>
      {
        Value::String(self.locate(side, uri, value))
      }
      Value::Object(object) => {
        let uri = object
          .get("targetUri")
          .or_else(|| object.get("uri"))
          .and_then(Value::as_str)
          .unwrap_or(uri);

        Value::Object(
          object
            .iter()
            .filter(|(key, _)| !matches!(key.as_str(), "targetUri" | "uri"))
            .map(|(key, value)| (key.clone(), self.normalize(side, uri, value)))
            .collect(),
        )
      }
      value => value.clone(),
    }
  }

  fn open(session: &mut Session, uri: &str, text: &str) {
    session.handle(
      &json!({
        "method": "textDocument/didOpen",
        "params": {
          "textDocument": {
            "languageId": "foo",
            "text": text,
            "uri": uri,
            "version": 1,
          },
        },
      })
      .to_string(),
    );
  }

  fn rename(&mut self, run: usize, offset: usize, name: &str) {
    let params = json!({"newName": name});

    let host = self.request(
      Side::Host,
      run,
      offset,
      "textDocument/rename",
      params.clone(),
    );

    let standalone = self.request(
      Side::Standalone,
      run,
      offset,
      "textDocument/rename",
      params,
    );

    assert_eq!(
      self.edits(Side::Host, &host),
      self.edits(Side::Standalone, &standalone),
      "rename",
    );
  }

  fn request(
    &mut self,
    side: Side,
    run: usize,
    offset: usize,
    method: &str,
    mut params: Value,
  ) -> Value {
    let (uri, position) = match side {
      Side::Host | Side::Plain => (
        HOST.to_owned(),
        position(&self.text, self.regions[run].start + offset),
      ),
      Side::Standalone => (
        Self::uri(run),
        position(&self.text[self.regions[run].clone()], offset),
      ),
    };

    params["textDocument"] = json!({"uri": uri});
    params["position"] = position;

    let response = Self::send(
      self.session(side),
      &json!({"id": 1, "method": method, "params": params}),
    );

    match response.get("error") {
      Some(error) => json!({"error": error["message"]}),
      None => response["result"].clone(),
    }
  }

  fn run(&self, range: &Range<usize>) -> Option<usize> {
    self
      .regions
      .iter()
      .position(|region| region.start <= range.start && range.end <= region.end)
  }

  fn semantic_tokens(&mut self) {
    let text = self.text.clone();

    let host = self.tokens(Side::Host, HOST, &text);

    let plain = self.tokens(Side::Plain, HOST, &text);

    let mut actual = Self::difference(host, &plain)
      .into_iter()
      .map(|(range, name)| match self.run(&range) {
        Some(run) => {
          let start = self.regions[run].start;
          format!("{run} {:?} {name}", range.start - start..range.end - start)
        }
        None => format!("host {range:?} {name}"),
      })
      .collect::<Vec<String>>();

    let mut expected = Vec::new();

    for run in 0..self.regions.len() {
      let text = &text[self.regions[run].clone()];

      for (range, name) in self.tokens(Side::Standalone, &Self::uri(run), text)
      {
        expected.push(format!("{run} {range:?} {name}"));
      }
    }

    actual.sort();
    expected.sort();

    assert_eq!(actual, expected, "semantic tokens");
  }

  fn send(session: &mut Session, message: &Value) -> Value {
    let id = message["id"].clone();

    session
      .handle(&message.to_string())
      .iter()
      .map(|message| serde_json::from_str::<Value>(message).unwrap())
      .find(|message| {
        message.get("id") == Some(&id) && message.get("method").is_none()
      })
      .unwrap()
  }

  fn session(&mut self, side: Side) -> &mut Session {
    match side {
      Side::Host => &mut self.host,
      Side::Plain => &mut self.plain,
      Side::Standalone => &mut self.standalone,
    }
  }

  fn shift(diagnostic: Diagnostic, start: usize) -> Diagnostic {
    let shift = |range: Range<usize>| range.start - start..range.end - start;

    Diagnostic {
      fixes: diagnostic
        .fixes
        .into_iter()
        .map(|mut fix| {
          for edit in &mut fix.edits {
            edit.range = shift(edit.range.clone());
          }

          fix
        })
        .collect(),
      labels: diagnostic
        .labels
        .into_iter()
        .map(|mut label| {
          if label.file.is_none() {
            label.range = shift(label.range.clone());
          }

          label
        })
        .collect(),
      range: shift(diagnostic.range),
      ..diagnostic
    }
  }

  fn text(
    tc: &TestCase,
    host: &Language,
    embedded: &str,
    language: &Language,
  ) -> Option<String> {
    let mut text = String::new();

    if embedded == "bar" {
      for _ in 0..draw(tc, 4) {
        text.push('\x60');

        for _ in 0..draw(tc, 8) {
          text.push_str(PIECES[draw(tc, PIECES.len() - 1)]);
        }

        text.push('\x60');

        text.push_str(SEPARATORS[draw(tc, SEPARATORS.len() - 1)]);
      }

      return Some(text);
    }

    let seed = tc.draw(generators::integers::<u64>());

    if tc.draw(generators::booleans()) {
      return Sampler::new(host, seed, 8).sample();
    }

    let mut sampler = Sampler::new(language, seed, 8);

    for _ in 0..=draw(tc, 3) {
      if let Some(sql) = sampler.sample() {
        text.push_str("query foo = \x60");
        text.push_str(&sql);
        text.push_str("\x60;\n");
      }
    }

    Some(text)
  }

  fn tokens(
    &mut self,
    side: Side,
    uri: &str,
    text: &str,
  ) -> Vec<(Range<usize>, String)> {
    let response = Self::send(
      self.session(side),
      &json!({
        "id": 1,
        "method": "textDocument/semanticTokens/full",
        "params": {"textDocument": {"uri": uri}},
      }),
    );

    let (types, modifiers) = &self.legends[side as usize];

    let data = response["result"]["data"]
      .as_array()
      .cloned()
      .unwrap_or_default();

    let mut line = 0;
    let mut character = 0;

    data
      .chunks(5)
      .map(|token| {
        let token = token
          .iter()
          .map(|value| value.as_u64().unwrap())
          .collect::<Vec<u64>>();

        if token[0] > 0 {
          character = 0;
        }

        line += token[0];
        character += token[1];

        let start =
          offset(text, &json!({"line": line, "character": character}));

        let end = offset(
          text,
          &json!({"line": line, "character": character + token[2]}),
        );

        let modifiers = modifiers
          .iter()
          .enumerate()
          .filter(|(i, _)| token[4] & (1 << i) != 0)
          .map(|(_, modifier)| modifier.as_str())
          .collect::<Vec<&str>>()
          .join(",");

        let kind = &types[usize::try_from(token[3]).unwrap()];

        (start..end, format!("{kind} {modifiers}"))
      })
      .collect()
  }

  fn uri(run: usize) -> String {
    format!("file:///{run:02}")
  }
}

#[derive(Clone, Copy)]
enum Side {
  Host,
  Plain,
  Standalone,
}

fn draw(tc: &TestCase, max: usize) -> usize {
  tc.draw(generators::integers::<usize>().max_value(max))
}

fn lines(text: &str) -> Vec<Range<usize>> {
  let mut lines = Vec::new();

  let mut start = 0;

  let mut chars = text.char_indices().peekable();

  while let Some((i, c)) = chars.next() {
    if c == '\r' && chars.peek().is_some_and(|&(_, c)| c == '\n') {
      chars.next();
      lines.push(start..i);
      start = i + 2;
    } else if matches!(c, '\r' | '\n') {
      lines.push(start..i);
      start = i + 1;
    }
  }

  lines.push(start..text.len());

  lines
}

fn offset(text: &str, position: &Value) -> usize {
  let line = usize::try_from(position["line"].as_u64().unwrap()).unwrap();

  let character =
    usize::try_from(position["character"].as_u64().unwrap()).unwrap();

  let Some(line) = lines(text).get(line).cloned() else {
    return text.len();
  };

  let mut units = 0;

  for (i, c) in text[line.clone()].char_indices() {
    if units >= character {
      return line.start + i;
    }

    units += c.len_utf16();
  }

  line.end
}

fn position(text: &str, offset: usize) -> Value {
  let lines = lines(text);

  let line = lines.iter().rposition(|line| line.start <= offset).unwrap();

  let range = &lines[line];

  let character = text[range.start..offset.min(range.end)]
    .encode_utf16()
    .count();

  json!({"line": line, "character": character})
}

#[hegel::test(test_cases = 1000)]
#[ignore = "compares injected regions with standalone documents"]
fn injection(tc: TestCase) {
  let fixture = if tc.draw(generators::booleans()) {
    Fixture::new(&tc, FOO, "bar", BAR)
  } else {
    Fixture::new(
      &tc,
      include_str!("../examples/queries.langue"),
      "sql",
      include_str!("../examples/sql.langue"),
    )
  };

  let Some(mut fixture) = fixture else {
    return;
  };

  fixture.diagnostics();

  fixture.semantic_tokens();

  for _ in 0..3 {
    let run = draw(&tc, fixture.regions.len() - 1);

    let text = &fixture.text[fixture.regions[run].clone()];

    let boundaries = text
      .char_indices()
      .map(|(i, _)| i)
      .chain([text.len()])
      .collect::<Vec<usize>>();

    let offset = boundaries[draw(&tc, boundaries.len() - 1)];

    tc.note(&format!("run {run} offset {offset}"));

    for method in [
      "textDocument/completion",
      "textDocument/definition",
      "textDocument/documentHighlight",
      "textDocument/hover",
      "textDocument/prepareRename",
    ] {
      fixture.compare(run, offset, method, json!({}));
    }

    fixture.compare(
      run,
      offset,
      "textDocument/references",
      json!({"context": {"includeDeclaration": tc.draw(generators::booleans())}}),
    );

    fixture.rename(run, offset, NAMES[draw(&tc, NAMES.len() - 1)]);
  }
}
