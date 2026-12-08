use super::*;

const LOOKBEHIND: usize = 3;

pub struct Decoder<'a> {
  accepted: RefCell<FxHashMap<Vec<SyntaxKind>, bool>>,
  bytes: Vec<u8>,
  cursor: Cursor,
  dfas: Vec<&'a ModeDfa>,
  language: &'a Language,
  lexemes: Vec<Lexeme>,
  snapshot: Option<Interpreter<'a, ()>>,
  tokens: usize,
}

impl<'a> Decoder<'a> {
  fn accepts(&self, kinds: &[SyntaxKind]) -> bool {
    if let Some(accepted) = self.accepted.borrow().get(kinds) {
      return *accepted;
    }

    let accepted = self.interpreter(kinds).accepts();

    self.accepted.borrow_mut().insert(kinds.to_vec(), accepted);

    accepted
  }

  fn commit(&mut self, lexeme: Lexeme) {
    let language = self.language;

    if !language.trivia(lexeme.kind) {
      self.tokens += 1;
    }

    if let Some(snapshot) = &mut self.snapshot {
      snapshot.push(lexeme);
      return;
    }

    self.lexemes.push(lexeme);

    if self.tokens >= LOOKBEHIND {
      self.snapshot = Some(Interpreter::detached(
        language,
        mem::take(&mut self.lexemes),
        language.entry,
      ));
    }
  }

  #[must_use]
  pub fn complete(&self) -> bool {
    let mut cursor = self.cursor.clone();

    let mut kinds = Vec::new();

    let closed =
      cursor.close(self.language, &self.dfas, &self.bytes, &mut |lexeme| {
        if !self.language.trivia(lexeme.kind) {
          kinds.push(lexeme.kind);
        }
      });

    closed.is_ok() && self.interpreter(&kinds).completes()
  }

  #[must_use]
  pub fn expected(&self) -> Vec<SyntaxKind> {
    let open = self.cursor.position > self.cursor.start;

    let candidates = if open {
      self.dfas[self.cursor.mode()]
        .live(self.cursor.state)
        .to_vec()
    } else {
      self
        .language
        .patterns
        .iter()
        .map(|(kind, _)| *kind)
        .collect()
    };

    candidates
      .into_iter()
      .filter(|kind| {
        !self.language.trivia(*kind)
          && self.language.modes.active(*kind, self.cursor.mode())
          && self.accepts(&[*kind])
      })
      .collect::<BTreeSet<SyntaxKind>>()
      .into_iter()
      .collect()
  }

  fn interpreter(&self, kinds: &[SyntaxKind]) -> Interpreter<'a, ()> {
    let synthetic = kinds.iter().map(|kind| Lexeme {
      kind: *kind,
      range: 0..0,
    });

    match &self.snapshot {
      Some(snapshot) => snapshot.extended(synthetic),
      None => Interpreter::detached(
        self.language,
        self.lexemes.iter().cloned().chain(synthetic).collect(),
        self.language.entry,
      ),
    }
  }

  fn live(&self, cursor: &Cursor, kinds: &[SyntaxKind]) -> bool {
    if cursor.position == cursor.start {
      return self.accepts(kinds);
    }

    let mut extended = kinds.to_vec();

    self.dfas[cursor.mode()]
      .live(cursor.state)
      .iter()
      .any(|kind| {
        if self.language.trivia(*kind) {
          return self.accepts(kinds);
        }

        extended.push(*kind);
        let accepted = self.accepts(&extended);
        extended.pop();
        accepted
      })
  }

  #[must_use]
  pub fn mask(&self, vocabulary: &Vocabulary) -> Vec<bool> {
    let mut walk = Walk {
      mask: vec![false; vocabulary.len()],
      stream: self.bytes.clone(),
      vocabulary,
    };

    self.walk(&mut walk, 0, &self.cursor, &[], &mut FxHashMap::default());

    walk.mask
  }

  #[must_use]
  pub fn new(language: &'a Language) -> Option<Self> {
    if !language.layouts.is_empty() {
      return None;
    }

    let dfas = language
      .scanner
      .dfas
      .iter()
      .map(Option::as_ref)
      .collect::<Option<Vec<&ModeDfa>>>()?;

    Some(Self {
      accepted: RefCell::new(FxHashMap::default()),
      bytes: Vec::new(),
      cursor: Cursor::new(&dfas),
      dfas,
      language,
      lexemes: Vec::new(),
      snapshot: None,
      tokens: 0,
    })
  }

  pub fn push(&mut self, bytes: &[u8]) -> bool {
    let language = self.language;

    let mut stream = self.bytes.clone();

    stream.extend_from_slice(bytes);

    let mut cursor = self.cursor.clone();

    let mut lexemes = Vec::new();

    let fed = cursor.feed(language, &self.dfas, &stream, &mut |lexeme| {
      lexemes.push(lexeme);
    });

    let kinds = lexemes
      .iter()
      .filter(|lexeme| !language.trivia(lexeme.kind))
      .map(|lexeme| lexeme.kind)
      .collect::<Vec<SyntaxKind>>();

    if fed.is_err() || !self.viable(&cursor, &stream, &kinds) {
      return false;
    }

    self.bytes = stream;

    self.cursor = cursor;

    for lexeme in lexemes {
      self.commit(lexeme);
    }

    self.settle();

    self.accepted.borrow_mut().clear();

    true
  }

  fn settle(&mut self) {
    let language = self.language;

    let Some(snapshot) = &mut self.snapshot else {
      return;
    };

    let Some(stop) = snapshot
      .lexemes()
      .iter()
      .enumerate()
      .rev()
      .filter(|(_, lexeme)| !language.trivia(lexeme.kind))
      .nth(LOOKBEHIND - 1)
      .map(|(index, _)| index)
    else {
      return;
    };

    snapshot.run(stop);

    snapshot.rebase();
  }

  fn split(
    &self,
    cursor: &Cursor,
    stream: &[u8],
    kinds: &[SyntaxKind],
  ) -> bool {
    let mut split = kinds.to_vec();

    let cursor =
      cursor.split(self.language, &self.dfas, stream, &mut |lexeme| {
        if !self.language.trivia(lexeme.kind) {
          split.push(lexeme.kind);
        }
      });

    match cursor {
      Some(Ok(cursor)) => self.viable(&cursor, stream, &split),
      Some(Err(_)) | None => false,
    }
  }

  #[must_use]
  pub fn text(&self) -> &[u8] {
    &self.bytes
  }

  fn viable(
    &self,
    cursor: &Cursor,
    stream: &[u8],
    kinds: &[SyntaxKind],
  ) -> bool {
    self.live(cursor, kinds) || self.split(cursor, stream, kinds)
  }

  fn walk(
    &self,
    walk: &mut Walk,
    node: usize,
    cursor: &Cursor,
    kinds: &[SyntaxKind],
    memo: &mut FxHashMap<(usize, StateID), bool>,
  ) {
    let vocabulary = walk.vocabulary;

    for &(byte, child) in &vocabulary.nodes[node].children {
      walk.stream.push(byte);

      let mut cursor = cursor.clone();

      let mut emitted = Vec::new();

      let fed =
        cursor.feed(self.language, &self.dfas, &walk.stream, &mut |lexeme| {
          if !self.language.trivia(lexeme.kind) {
            emitted.push(lexeme.kind);
          }
        });

      match fed {
        Err(Stop::Quit) => vocabulary.fill(child, &mut walk.mask),
        Err(Stop::Dead) => {}
        Ok(()) if emitted.is_empty() => {
          let key = (cursor.mode(), cursor.state);

          let live = if let Some(live) = memo.get(&key) {
            *live
          } else {
            let live = self.live(&cursor, kinds);
            memo.insert(key, live);
            live
          };

          let viable = live || self.split(&cursor, &walk.stream, kinds);

          if viable {
            for token in &vocabulary.nodes[child].tokens {
              walk.mask[*token] = true;
            }

            self.walk(walk, child, &cursor, kinds, memo);
          }
        }
        Ok(()) => {
          let kinds = kinds
            .iter()
            .copied()
            .chain(emitted)
            .collect::<Vec<SyntaxKind>>();

          if self.viable(&cursor, &walk.stream, &kinds) {
            for token in &vocabulary.nodes[child].tokens {
              walk.mask[*token] = true;
            }

            self.walk(walk, child, &cursor, &kinds, &mut FxHashMap::default());
          }
        }
      }

      walk.stream.pop();
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  const GRAMMAR: &str = r#"
    grammar foo;
    token bar = /[a-z]+/;
    token baz = /"[a-z]*"/;
    trivia space = /\s+/;
    Qux = Quux*;
    Quux = 'let' bar '=' (bar | baz) ';' | 'do' '{' Qux '}';
  "#;

  #[test]
  fn complete() {
    #[track_caller]
    fn case(text: &str, expected: bool) {
      let language = GRAMMAR.parse::<Language>().unwrap();

      let mut decoder = Decoder::new(&language).unwrap();

      assert!(decoder.push(text.as_bytes()), "{text:?}");

      assert_eq!(decoder.complete(), expected, "{text:?}");
    }

    case("", true);
    case("let a = b;", true);
    case("let a = b", false);
    case("do { let a = \"b\"; } ", true);
    case("do {", false);
  }

  #[test]
  fn layout() {
    let language = "
      grammar foo;
      layout bar: indent;
      layout baz: dedent;
      layout qux: newline;
      Quux = 'a' qux bar 'b' qux baz;
    "
    .parse::<Language>()
    .unwrap();

    assert!(Decoder::new(&language).is_none());
  }

  #[test]
  fn mask() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      let language = GRAMMAR.parse::<Language>().unwrap();

      let mut decoder = Decoder::new(&language).unwrap();

      assert!(decoder.push(text.as_bytes()), "{text:?}");

      let tokens = [
        " ", ";", "=", "a", "a;", "do", "le", "let", "let a", "x =", "\"",
        "\"a", "\"a\";", "{", "}", "0",
      ];

      let mask = decoder.mask(&Vocabulary::new(tokens));

      assert_eq!(
        tokens
          .iter()
          .zip(mask)
          .filter(|(_, allowed)| *allowed)
          .map(|(token, _)| *token)
          .collect::<Vec<&str>>(),
        expected,
        "{text:?}",
      );
    }

    case("", &[" ", "do", "le", "let", "let a"]);
    case("let", &[" "]);
    case("let a", &[" ", "=", "a", "do", "le", "let", "x ="]);
    case(
      "let a =",
      &[" ", "a", "a;", "do", "le", "let", "\"", "\"a", "\"a\";"],
    );
    case("do { let a = a;", &[" ", "do", "le", "let", "let a", "}"]);
  }

  #[test]
  fn push() {
    #[track_caller]
    fn case(chunks: &[&str], expected: &[bool]) {
      let language = GRAMMAR.parse::<Language>().unwrap();

      let mut decoder = Decoder::new(&language).unwrap();

      assert_eq!(
        chunks
          .iter()
          .map(|chunk| decoder.push(chunk.as_bytes()))
          .collect::<Vec<bool>>(),
        expected,
      );
    }

    case(&["l", "et", " a", " =", " \"b", "\"", ";"], &[true; 7]);
    case(&["let", " =", " a"], &[true, false, true]);
    case(&["x"], &[false]);
    case(&["do { do { let a = b; } }", "}"], &[true, false]);
  }
}
