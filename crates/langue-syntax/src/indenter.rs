use super::*;

const CLOSERS: &[u8] = b")]}";

const OPENERS: &[u8] = b"([{";

const TAB: usize = 8;

#[derive(Clone)]
pub(crate) struct Indenter {
  brackets: usize,
  indents: Vec<(usize, usize)>,
  line: Line,
  mismatch: bool,
  modes: usize,
  pending: Option<(usize, Vec<Lexeme>)>,
}

impl Indenter {
  fn column(text: &[u8], start: usize) -> (usize, usize) {
    let line = text[..start]
      .iter()
      .rposition(|byte| *byte == b'\n')
      .map_or(0, |newline| newline + 1);

    text[line..start]
      .iter()
      .filter(|byte| **byte & 0xC0 != 0x80)
      .fold((0, 0), |(column, alternate), byte| match byte {
        b'\t' => (column / TAB * TAB + TAB, alternate + 1),
        b'\x0c' => (0, 0),
        _ => (column + 1, alternate + 1),
      })
  }

  fn consistent(&self, (column, alternate): (usize, usize)) -> bool {
    let (current, outer) = self.current();

    if column > current {
      return alternate > outer;
    }

    self
      .indents
      .iter()
      .find(|(indent, _)| *indent == column)
      .is_none_or(|(_, level)| *level == alternate)
  }

  fn current(&self) -> (usize, usize) {
    self.indents.last().copied().unwrap_or_default()
  }

  fn dedent(
    &mut self,
    language: &Language,
    column: (usize, usize),
    position: usize,
    emit: &mut impl FnMut(Lexeme),
  ) {
    while column.0 < self.current().0 {
      let outer = self.indents[self.indents.len() - 2].0;

      if outer < column.0 && language.layouts.contains_key(&Layout::Dedent) {
        if let Some(current) = self.indents.last_mut() {
          *current = column;
        }

        self.mismatch = true;

        return;
      }

      self.indents.pop();
      Self::emit(language, Layout::Dedent, position, emit);
    }
  }

  fn emit(
    language: &Language,
    layout: Layout,
    position: usize,
    emit: &mut impl FnMut(Lexeme),
  ) {
    if let Some(kind) = language.layouts.get(&layout) {
      emit(Lexeme {
        kind: *kind,
        range: position..position,
      });
    }
  }

  fn ends_line(
    &self,
    language: &Language,
    text: &[u8],
    lexeme: &Lexeme,
  ) -> bool {
    self.line == Line::Content
      && self.brackets == 0
      && self.modes == 0
      && language.trivia(lexeme.kind)
      && str::from_utf8(&text[lexeme.range.clone()]).is_ok_and(|text| {
        text.contains('\n') && text.chars().all(char::is_whitespace)
      })
  }

  pub(crate) fn finish(
    &mut self,
    language: &Language,
    end: usize,
    emit: &mut impl FnMut(Lexeme),
  ) {
    self.resolve(language, (0, 0), emit);

    if self.line == Line::Content {
      Self::emit(language, Layout::Newline, end, emit);
    }

    self.dedent(language, (0, 0), end, emit);
  }

  fn indent(
    &mut self,
    language: &Language,
    column: (usize, usize),
    position: usize,
    emit: &mut impl FnMut(Lexeme),
  ) {
    if column.0 > self.current().0 {
      self.indents.push(column);
      Self::emit(language, Layout::Indent, position, emit);
    }
  }

  pub(crate) fn layout(
    language: &Language,
    text: &str,
    lexemes: &[Lexeme],
  ) -> Vec<Lexeme> {
    let mut indenter = Self::new();

    let mut output = Vec::with_capacity(lexemes.len());

    let mut emit = |lexeme| output.push(lexeme);

    for lexeme in lexemes {
      indenter.push(language, text.as_bytes(), lexeme.clone(), &mut emit);
    }

    indenter.finish(language, text.len(), &mut emit);

    output
  }

  fn nest(&mut self, text: &[u8], lexeme: &Lexeme) {
    if self.modes > 0 {
      return;
    }

    let text = &text[lexeme.range.clone()];

    if text.last().is_some_and(|byte| OPENERS.contains(byte)) {
      self.brackets += 1;
    } else if text.first().is_some_and(|byte| CLOSERS.contains(byte)) {
      self.brackets = self.brackets.saturating_sub(1);
    }
  }

  pub(crate) fn new() -> Self {
    Self {
      brackets: 0,
      indents: vec![(0, 0)],
      line: Line::Start,
      mismatch: false,
      modes: 0,
      pending: None,
    }
  }

  pub(crate) fn push(
    &mut self,
    language: &Language,
    text: &[u8],
    lexeme: Lexeme,
    emit: &mut impl FnMut(Lexeme),
  ) {
    if self.ends_line(language, text, &lexeme) {
      Self::emit(language, Layout::Newline, lexeme.range.start, emit);
      self.pending = Some((lexeme.range.start, Vec::new()));
      self.line = Line::Start;
    } else if !language.trivia(lexeme.kind) {
      let column = Self::column(text, lexeme.range.start);

      self.resolve(language, column, emit);

      if self.line == Line::Start {
        if self.mismatch {
          self.mismatch = false;
          emit(Lexeme {
            kind: SyntaxKind::ERROR_TOKEN,
            range: lexeme.range.start..lexeme.range.start,
          });
        }

        self.indent(language, column, lexeme.range.start, emit);
      }

      self.line = Line::Content;
      self.nest(text, &lexeme);
    }

    match language.modes.action(lexeme.kind) {
      Some(Action::Pop) => self.modes = self.modes.saturating_sub(1),
      Some(Action::Push(_)) => self.modes += 1,
      None => {}
    }

    match &mut self.pending {
      Some((_, held)) => held.push(lexeme),
      None => emit(lexeme),
    }
  }

  fn resolve(
    &mut self,
    language: &Language,
    column: (usize, usize),
    emit: &mut impl FnMut(Lexeme),
  ) {
    let Some((position, held)) = self.pending.take() else {
      return;
    };

    self.dedent(language, column, position, emit);

    if !self.consistent(column) {
      emit(Lexeme {
        kind: SyntaxKind::ERROR_TOKEN,
        range: position..position,
      });
    }

    for lexeme in held {
      emit(lexeme);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn layout() {
    #[track_caller]
    fn case(text: &str, expected: &[&str]) {
      let language = r"
        grammar foo;
        mode bar;
        layout indent: indent;
        layout dedent: dedent;
        layout newline: newline;
        token baz = /[a-z]+/;
        token open = /</ @push(bar);
        token close = />/ @mode(bar) @pop;
        token qux = /[^>]+/ @mode(bar);
        trivia space = /\s+/;
        Quux = (baz | open qux close | '(' | ')' | indent | dedent | newline)*;
      "
      .parse::<Language>()
      .unwrap();

      assert_eq!(
        language
          .lex(text)
          .iter()
          .filter(|lexeme| !language.trivia(lexeme.kind))
          .map(|lexeme| {
            format!(
              "{}@{}..{}",
              language.name(lexeme.kind),
              lexeme.range.start,
              lexeme.range.end,
            )
          })
          .collect::<Vec<String>>(),
        expected,
      );
    }

    case(
      "a\n  b",
      &[
        "baz@0..1",
        "newline@1..1",
        "indent@4..4",
        "baz@4..5",
        "newline@5..5",
        "dedent@5..5",
      ],
    );

    case(
      "a\n\n  b\nc\n",
      &[
        "baz@0..1",
        "newline@1..1",
        "indent@5..5",
        "baz@5..6",
        "newline@6..6",
        "dedent@6..6",
        "baz@7..8",
        "newline@8..8",
      ],
    );

    case(
      "a\n    b\n  c",
      &[
        "baz@0..1",
        "newline@1..1",
        "indent@6..6",
        "baz@6..7",
        "newline@7..7",
        "ERROR_TOKEN@10..10",
        "baz@10..11",
        "newline@11..11",
        "dedent@11..11",
      ],
    );

    case(
      "a\n\x0c  b",
      &[
        "baz@0..1",
        "newline@1..1",
        "indent@5..5",
        "baz@5..6",
        "newline@6..6",
        "dedent@6..6",
      ],
    );

    case(
      "(a\nb)\nc",
      &[
        "'('@0..1",
        "baz@1..2",
        "baz@3..4",
        "')'@4..5",
        "newline@5..5",
        "baz@6..7",
        "newline@7..7",
      ],
    );

    case(
      "<a\nb>\nc",
      &[
        "open@0..1",
        "qux@1..4",
        "close@4..5",
        "newline@5..5",
        "baz@6..7",
        "newline@7..7",
      ],
    );
  }
}
