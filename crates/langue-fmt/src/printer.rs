use super::*;

pub(crate) struct Printer<'a> {
  depth: usize,
  ends: Vec<usize>,
  gap: Gap,
  indents: HashMap<usize, usize>,
  language: &'a Language,
  newline: &'static str,
  output: String,
  starts: Vec<usize>,
  text: &'a str,
}

impl<'a> Printer<'a> {
  fn block(language: &Language, node: &SyntaxNode) -> Option<Range<usize>> {
    let mut children = Self::children(language, node).peekable();

    if children.peek().is_none()
      || !children.all(|child| child.as_node().is_some())
    {
      return None;
    }

    if Self::bracketed(language, node) {
      return None;
    }

    let previous = iter::successors(
      node.prev_sibling_or_token(),
      SyntaxElement::prev_sibling_or_token,
    )
    .find(|sibling| match sibling {
      NodeOrToken::Node(_) => true,
      NodeOrToken::Token(token) => !language.trivia(token.kind()),
    })?;

    let NodeOrToken::Token(previous) = previous else {
      return None;
    };

    if previous.text().ends_with(['(', '[', '{']) {
      return None;
    }

    let range = node.text_range();

    Some(usize::from(range.start())..usize::from(range.end()))
  }

  fn bracketed(language: &Language, node: &SyntaxNode) -> bool {
    let (Some(first), Some(last)) = (node.first_token(), node.last_token())
    else {
      return false;
    };

    let Some(parent) = first.parent() else {
      return false;
    };

    if last.parent().as_ref() != Some(&parent) {
      return false;
    }

    let mut regions = Vec::new();

    Self::brackets(language, &parent, &mut regions);

    regions.contains(
      &(usize::from(first.text_range().end())
        ..usize::from(last.text_range().start())),
    )
  }

  fn brackets(
    language: &Language,
    node: &SyntaxNode,
    regions: &mut Vec<Range<usize>>,
  ) {
    let mut opens = Vec::<SyntaxToken>::new();

    for token in
      Self::children(language, node).filter_map(NodeOrToken::into_token)
    {
      let text = token.text();

      let open = match text {
        ")" => '(',
        "]" => '[',
        "}" => '{',
        _ if text.ends_with(['(', '[', '{']) => {
          opens.push(token);
          continue;
        }
        _ => continue,
      };

      if opens.last().is_some_and(|last| last.text().ends_with(open))
        && let Some(open) = opens.pop()
      {
        regions.push(
          usize::from(open.text_range().end())
            ..usize::from(token.text_range().start()),
        );
      }
    }
  }

  fn children(
    language: &Language,
    node: &SyntaxNode,
  ) -> impl Iterator<Item = SyntaxElement> {
    node.children_with_tokens().filter(|child| match child {
      NodeOrToken::Node(_) => true,
      NodeOrToken::Token(token) => !language.trivia(token.kind()),
    })
  }

  fn finish(mut self, lexemes: &[Lexeme]) -> Result<String, Vec<Diagnostic>> {
    if matches!(self.gap, Gap::Lines(_)) && !self.output.is_empty() {
      self.newlines(1);
    }

    let formatted = self.language.lex(&self.output);

    if self.significant(self.text, lexemes)
      != self.significant(&self.output, &formatted)
    {
      return Err(vec![Diagnostic::new(
        "formatting would change the meaning of the text",
        0..0,
      )]);
    }

    Ok(self.output)
  }

  pub(crate) fn format(
    language: &'a Language,
    text: &'a str,
  ) -> Result<String, Vec<Diagnostic>> {
    let parse = language.parse(text);

    if !parse.errors.is_empty() {
      return Err(parse.errors);
    }

    Self::print(language, text, &parse.syntax(), &parse.lexemes)
  }

  fn indent(&mut self, token: &SyntaxToken) -> usize {
    let start = usize::from(token.text_range().start());

    let indent = match token.parent() {
      Some(parent) if usize::from(parent.text_range().start()) < start => {
        let parent = Self::line(self.text, parent.text_range().start().into());

        let indentation = Self::indentation(self.text, parent);

        self.indents.get(&parent).copied().unwrap_or(indentation)
          + (start - Self::line(self.text, start)).saturating_sub(indentation)
      }
      _ => {
        let opened = self.starts.partition_point(|region| *region <= start);

        let closed = self.ends.partition_point(|region| *region <= start);

        (opened - closed + self.depth) * self.language.indent
      }
    };

    self.indents.insert(Self::line(self.text, start), indent);

    indent
  }

  fn indentation(text: &str, line: usize) -> usize {
    text[line..].len() - text[line..].trim_start_matches([' ', '\t']).len()
  }

  fn line(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |newline| newline + 1)
  }

  fn newlines(&mut self, count: usize) {
    if self.newline == "\r\n" && self.output.ends_with('\r') {
      self.output.pop();
    }

    self.output.push_str(&self.newline.repeat(count));
  }

  fn print(
    language: &'a Language,
    text: &'a str,
    root: &SyntaxNode,
    lexemes: &[Lexeme],
  ) -> Result<String, Vec<Diagnostic>> {
    let regions = Self::regions(language, root);

    let mut starts = regions
      .iter()
      .map(|region| region.start)
      .collect::<Vec<usize>>();

    starts.sort_unstable();

    let mut ends = regions
      .iter()
      .map(|region| region.end)
      .collect::<Vec<usize>>();

    ends.sort_unstable();

    let start = lexemes
      .iter()
      .find(|lexeme| {
        !language.trivia(lexeme.kind)
          || !text[lexeme.range.clone()].chars().all(char::is_whitespace)
      })
      .map_or(text.len(), |lexeme| lexeme.range.start);

    let rest = &text[start..];

    let newline = match rest.find('\n') {
      Some(newline) if rest[..newline].ends_with('\r') => "\r\n",
      _ => "\n",
    };

    let mut printer = Self {
      depth: 0,
      ends,
      gap: Gap::None,
      indents: HashMap::new(),
      language,
      newline,
      output: String::new(),
      starts,
      text,
    };

    for token in root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
    {
      printer.token(&token);
    }

    printer.finish(lexemes)
  }

  fn regions(language: &Language, root: &SyntaxNode) -> Vec<Range<usize>> {
    let mut regions = Vec::new();

    for node in root.descendants() {
      Self::brackets(language, &node, &mut regions);

      if let Some(region) = Self::block(language, &node) {
        regions.push(region);
      }
    }

    regions
  }

  fn significant<'t>(
    &self,
    text: &'t str,
    lexemes: &[Lexeme],
  ) -> Vec<(SyntaxKind, &'t str)> {
    lexemes
      .iter()
      .map(|lexeme| (lexeme.kind, &text[lexeme.range.clone()]))
      .filter(|(kind, text)| !self.whitespace(*kind, text))
      .collect()
  }

  fn token(&mut self, token: &SyntaxToken) {
    let contents = token.text();

    if contents.is_empty() {
      match self.language.layout(token.kind()) {
        Some(Layout::Dedent) => self.depth = self.depth.saturating_sub(1),
        Some(Layout::Indent) => self.depth += 1,
        Some(Layout::Newline) | None => {}
      }

      return;
    }

    if self.whitespace(token.kind(), contents) {
      self.gap = self.gap.whitespace(contents.matches('\n').count());
      return;
    }

    match self.gap {
      Gap::Lines(lines) if !self.output.is_empty() => {
        self.newlines(lines.min(2));
        let indent = self.indent(token);
        self.output.extend(iter::repeat_n(' ', indent));
      }
      Gap::Space
        if !self.output.is_empty()
          && !self.output.ends_with(char::is_whitespace)
          && !contents.starts_with(char::is_whitespace) =>
      {
        self.output.push(' ');
      }
      Gap::Lines(_) | Gap::None | Gap::Space => {}
    }

    self.output.push_str(contents);

    self.gap = Gap::None;
  }

  fn whitespace(&self, kind: SyntaxKind, text: &str) -> bool {
    self.language.trivia(kind) && text.chars().all(char::is_whitespace)
  }
}

pub fn format(
  language: &Language,
  text: &str,
) -> Result<String, Vec<Diagnostic>> {
  Printer::format(language, text)
}

pub fn format_node(
  language: &Language,
  node: &SyntaxNode,
) -> Result<String, Vec<Diagnostic>> {
  let root = node.clone_subtree();

  let text = root.to_string();

  Printer::print(language, &text, &root, &language.lex(&text))
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn format_node() {
    let language = r"
      grammar foo;
      indent 4;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = Item*;
      Item = Group: '{' Items '}' | Name: name;
    "
    .parse::<Language>()
    .unwrap();

    let group = language
      .parse("{\n{\na\n}\n}")
      .syntax()
      .descendants()
      .filter(|node| node.text().to_string().starts_with('{'))
      .last()
      .unwrap();

    assert_eq!(
      super::format_node(&language, &group).unwrap(),
      "{\n    a\n}",
    );
  }

  #[test]
  fn indent() {
    let language = r"
      grammar foo;
      indent 4;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Items = Item*;
      Item = Group: '{' Items '}' | Name: name;
    "
    .parse::<Language>()
    .unwrap();

    assert_eq!(
      Printer::format(&language, "{\n{\na\n}\n}").unwrap(),
      "{\n    {\n        a\n    }\n}",
    );
  }

  #[test]
  fn format() {
    #[track_caller]
    fn case(text: &str, expected: Result<&str, Vec<Diagnostic>>) {
      let language = r"
        grammar foo;
        token name = /[a-z]+/;
        token call = /[a-z]+\(/;
        token index = /[a-z]+\[/;
        token phrase = /<[a-z]+( [a-z]+)*/;
        trivia space = /\s+/;
        trivia comment = /#[^\n]*/;
        Items = Item*;
        Item =
          | Group: '{' Items '}'
          | List: '[' Items ']'
          | Block: 'do' Items 'end'
          | Call: call Item ')'
          | Index: index Items ']'
          | Name: name
          | Phrase: phrase
          | Let: 'let' Value;
        Value = Item;
      "
      .parse::<Language>()
      .unwrap();

      let formatted = Printer::format(&language, text);

      if let Ok(formatted) = &formatted {
        assert_eq!(language.parse(formatted).errors, Vec::new());
      }

      assert_eq!(formatted, expected.map(str::to_owned));
    }

    case("a   b", Ok("a b"));
    case("a  \nb", Ok("a\nb"));
    case("a\n\n\n\nb\n", Ok("a\n\nb\n"));
    case("{\na\n}", Ok("{\n  a\n}"));
    case("{\n{\na\n}\n}", Ok("{\n  {\n    a\n  }\n}"));
    case("do\na\nend", Ok("do\n  a\nend"));
    case("[\na\n]", Ok("[\n  a\n]"));
    case("a\r\n\r\n\r\nb\r\n", Ok("a\r\n\r\nb\r\n"));
    case("{\r\na\n}", Ok("{\r\n  a\r\n}"));
    case("{\na\r\n}", Ok("{\n  a\n}"));
    case("# a\r\nb", Ok("# a\r\nb"));
    case("\n# a\r\nb\nc", Ok("# a\r\nb\r\nc"));
    case("f(\na\n)", Ok("f(\n  a\n)"));
    case("f[\na\n]", Ok("f[\n  a\n]"));
    case("let {\na\n}", Ok("let {\n  a\n}"));
    case(
      "<a  b",
      Err(vec![Diagnostic::new(
        "formatting would change the meaning of the text",
        0..0,
      )]),
    );
    case(
      "{",
      Err(vec![Diagnostic::new(
        "expected `'}'`, found end of file",
        1..1,
      )]),
    );
  }
}
