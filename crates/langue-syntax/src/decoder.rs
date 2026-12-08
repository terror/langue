use super::*;

const LOOKBEHIND: usize = 3;

type Slices =
  Rc<RefCell<FxHashMap<(usize, usize, StateID, bool), Rc<TokenSlice>>>>;

pub struct Decoder<'a> {
  accepted: RefCell<FxHashMap<Vec<SyntaxKind>, bool>>,
  bytes: Vec<u8>,
  cursor: Cursor,
  dfas: Vec<&'a ModeDfa>,
  language: &'a Language,
  lexemes: Vec<Lexeme>,
  slices: Slices,
  snapshot: Option<Interpreter<'a, ()>>,
  tokens: usize,
  vocabulary: &'a Vocabulary,
}

impl Clone for Decoder<'_> {
  fn clone(&self) -> Self {
    Self {
      accepted: RefCell::new(FxHashMap::default()),
      bytes: self.bytes.clone(),
      cursor: self.cursor.clone(),
      dfas: self.dfas.clone(),
      language: self.language,
      lexemes: self.lexemes.clone(),
      slices: self.slices.clone(),
      snapshot: self
        .snapshot
        .as_ref()
        .map(|snapshot| snapshot.extended(iter::empty())),
      tokens: self.tokens,
      vocabulary: self.vocabulary,
    }
  }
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

    let mut collect = |lexeme: Lexeme| {
      if self.kept(lexeme.kind) {
        kinds.push(lexeme.kind);
      }
    };

    let closed =
      cursor.close(self.language, &self.dfas, &self.bytes, &mut collect);

    cursor.finish(self.language, &self.bytes, &mut collect);

    closed.is_ok() && self.interpreter(&kinds).completes()
  }

  #[must_use]
  pub fn expected(&self) -> Vec<SyntaxKind> {
    let language = self.language;

    let continuing = if self.cursor.open() {
      self.dfas[self.cursor.mode()]
        .live(self.cursor.state)
        .iter()
        .copied()
        .filter(|kind| {
          !language.trivia(*kind)
            && self.accepts(&self.cursor.layout(language, &self.bytes, *kind))
        })
        .collect()
    } else {
      Vec::new()
    };

    let mut cursor = self.cursor.clone();

    let mut kinds = Vec::new();

    let closed =
      cursor.close(language, &self.dfas, &self.bytes, &mut |lexeme| {
        if self.kept(lexeme.kind) {
          kinds.push(lexeme.kind);
        }
      });

    let following = if closed.is_ok() {
      language
        .patterns
        .iter()
        .map(|(kind, _)| *kind)
        .filter(|kind| {
          !language.trivia(*kind)
            && language.modes.active(*kind, cursor.mode())
            && self.accepts(
              &[
                kinds.as_slice(),
                &cursor.layout(language, &self.bytes, *kind),
              ]
              .concat(),
            )
        })
        .collect()
    } else {
      Vec::new()
    };

    continuing
      .into_iter()
      .chain(following)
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

  fn kept(&self, kind: SyntaxKind) -> bool {
    !self.language.trivia(kind) || !self.language.immediates.is_empty()
  }

  fn live(&self, cursor: &Cursor, stream: &[u8], kinds: &[SyntaxKind]) -> bool {
    if !cursor.open() {
      return self.accepts(kinds);
    }

    self.lives(cursor, cursor.state, stream, kinds)
  }

  fn lives(
    &self,
    cursor: &Cursor,
    state: StateID,
    stream: &[u8],
    kinds: &[SyntaxKind],
  ) -> bool {
    self.dfas[cursor.mode()].live(state).iter().any(|kind| {
      let layout = cursor.layout(self.language, stream, *kind);

      self.accepts(&[kinds, &layout].concat())
    })
  }

  #[must_use]
  pub fn mask(&self) -> Vec<bool> {
    let mut walk = Walk {
      mask: vec![false; self.vocabulary.len()],
      stream: self.bytes.clone(),
    };

    self.walk(&mut walk, 0, &self.cursor, &[]);

    walk.mask
  }

  #[must_use]
  pub fn new(
    language: &'a Language,
    vocabulary: &'a Vocabulary,
  ) -> Option<Self> {
    let dfas = language
      .scanner
      .dfas
      .iter()
      .map(Option::as_ref)
      .collect::<Option<Vec<&ModeDfa>>>()?;

    Some(Self {
      accepted: RefCell::new(FxHashMap::default()),
      bytes: Vec::new(),
      cursor: Cursor::new(language, &dfas),
      dfas,
      language,
      lexemes: Vec::new(),
      slices: Rc::new(RefCell::new(FxHashMap::default())),
      snapshot: None,
      tokens: 0,
      vocabulary,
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
      .filter(|lexeme| self.kept(lexeme.kind))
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

  fn slice(&self, node: usize, cursor: &Cursor) -> Rc<TokenSlice> {
    let key = (node, cursor.mode(), cursor.state, cursor.open());

    if let Some(slice) = self.slices.borrow().get(&key) {
      return slice.clone();
    }

    let slice = Rc::new(TokenSlice::new(
      self.dfas[cursor.mode()],
      self.vocabulary,
      node,
      cursor.state,
      cursor.open(),
    ));

    self.slices.borrow_mut().insert(key, slice.clone());

    slice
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
        if self.kept(lexeme.kind) {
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
    self.live(cursor, stream, kinds) || self.split(cursor, stream, kinds)
  }

  fn visit(
    &self,
    walk: &mut Walk,
    byte: u8,
    child: usize,
    cursor: &Cursor,
    kinds: &[SyntaxKind],
  ) {
    walk.stream.push(byte);

    let mut cursor = cursor.clone();

    let mut emitted = Vec::new();

    let fed =
      cursor.feed(self.language, &self.dfas, &walk.stream, &mut |lexeme| {
        if self.kept(lexeme.kind) {
          emitted.push(lexeme.kind);
        }
      });

    match fed {
      Err(Stop::Quit) => self.vocabulary.fill(child, &mut walk.mask),
      Err(Stop::Dead) => {}
      Ok(()) => {
        let kinds = kinds
          .iter()
          .copied()
          .chain(emitted)
          .collect::<Vec<SyntaxKind>>();

        if self.viable(&cursor, &walk.stream, &kinds) {
          for token in &self.vocabulary.nodes[child].tokens {
            walk.mask[*token] = true;
          }

          self.walk(walk, child, &cursor, &kinds);
        }
      }
    }

    walk.stream.pop();
  }

  fn walk(
    &self,
    walk: &mut Walk,
    node: usize,
    cursor: &Cursor,
    kinds: &[SyntaxKind],
  ) {
    let slice = self.slice(node, cursor);

    let mode = cursor.mode();

    let dfa = self.dfas[mode];

    let depth = walk.stream.len() - self.bytes.len();

    for group in &slice.groups {
      if self.lives(cursor, group.state, &walk.stream, kinds) {
        for member in &group.members {
          walk.mask[member.token] = true;
        }

        continue;
      }

      if dfa.kind(dfa.eoi(group.state)).is_some() {
        continue;
      }

      for member in &group.members {
        let probe = cursor.advance(group.state, member.length, member.accept);

        let mut stream = walk.stream.clone();

        stream
          .extend_from_slice(&self.vocabulary.tokens[member.token][depth..]);

        if self.split(&probe, &stream, kinds) {
          walk.mask[member.token] = true;
        }
      }
    }

    for boundary in &slice.boundaries {
      let probe =
        cursor.advance(boundary.state, boundary.bytes.len(), boundary.accept);

      let len = walk.stream.len();

      walk.stream.extend_from_slice(&boundary.bytes);

      for &(byte, child) in &boundary.children {
        self.visit(walk, byte, child, &probe, kinds);
      }

      walk.stream.truncate(len);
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

      let vocabulary = Vocabulary::new::<&str>([]);

      let mut decoder = Decoder::new(&language, &vocabulary).unwrap();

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
  fn expected() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      let language = GRAMMAR.parse::<Language>().unwrap();

      let vocabulary = Vocabulary::new::<&str>([]);

      let mut decoder = Decoder::new(&language, &vocabulary).unwrap();

      assert!(decoder.push(text.as_bytes()), "{text:?}");

      assert_eq!(
        decoder
          .expected()
          .into_iter()
          .map(|kind| language.name(kind))
          .collect::<Vec<&str>>(),
        expected,
        "{text:?}",
      );
    }

    case("", &["'let'", "'do'"]);
    case("let a", &["'='", "bar"]);
    case("let a = \"b", &["baz"]);
    case("do { let a = b; ", &["'let'", "'do'", "'}'"]);
  }

  #[test]
  fn immediate() {
    #[track_caller]
    fn case(chunks: &[&str], expected: &[bool]) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = /\s+/;
        Baz = '[' '[' @immediate bar ']' ']' @immediate;
      "
      .parse::<Language>()
      .unwrap();

      let vocabulary = Vocabulary::new::<&str>([]);

      let mut decoder = Decoder::new(&language, &vocabulary).unwrap();

      assert_eq!(
        chunks
          .iter()
          .map(|chunk| decoder.push(chunk.as_bytes()))
          .collect::<Vec<bool>>(),
        expected,
      );
    }

    case(&["[[a]]"], &[true]);
    case(&["[ ["], &[false]);
    case(&["[", " ", "["], &[true, true, false]);
    case(&["[[a] ]"], &[false]);
  }

  #[test]
  fn layout() {
    #[track_caller]
    fn case(text: &str, expected: Option<bool>) {
      let language = "
        grammar foo;
        layout indent: indent;
        layout dedent: dedent;
        layout newline: newline;
        token bar = /[a-z]+/;
        trivia space = /[ \\n]+/;
        Baz = Qux*;
        Qux = bar newline | bar ':' newline indent Qux+ dedent;
      "
      .parse::<Language>()
      .unwrap();

      let vocabulary = Vocabulary::new::<&str>([]);

      let mut decoder = Decoder::new(&language, &vocabulary).unwrap();

      assert_eq!(
        decoder.push(text.as_bytes()).then(|| decoder.complete()),
        expected,
        "{text:?}",
      );
    }

    case("a\n", Some(true));
    case("a:\n  b\n", Some(true));
    case("a:\n  b", Some(true));
    case("a:\n  b\nc", Some(true));
    case("a:\n", Some(false));
    case("a:\nb", None);
    case("a:\n    b\n  c", None);
  }

  #[test]
  fn mask() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      let language = GRAMMAR.parse::<Language>().unwrap();

      let tokens = [
        " ", ";", "=", "a", "a;", "do", "le", "let", "let a", "x =", "\"",
        "\"a", "\"a\";", "{", "}", "0",
      ];

      let vocabulary = Vocabulary::new(tokens);

      let mut decoder = Decoder::new(&language, &vocabulary).unwrap();

      assert!(decoder.push(text.as_bytes()), "{text:?}");

      let mask = decoder.mask();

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

      let vocabulary = Vocabulary::new::<&str>([]);

      let mut decoder = Decoder::new(&language, &vocabulary).unwrap();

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
