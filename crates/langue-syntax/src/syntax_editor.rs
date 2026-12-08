use super::*;

#[derive(Debug)]
pub struct SyntaxEditor {
  anchors: Vec<Range<usize>>,
  deletions: Vec<SyntaxElement>,
  edits: Vec<Edit>,
  nodes: Vec<(Range<usize>, SyntaxNode)>,
  root: SyntaxNode,
}

impl SyntaxEditor {
  fn adjacent(
    language: &Language,
    end: &SyntaxToken,
    start: &SyntaxToken,
  ) -> bool {
    if start.text_range().start() <= end.text_range().end() {
      return true;
    }

    iter::successors(end.next_token(), SyntaxToken::next_token)
      .take_while(|token| token != start)
      .all(|token| Self::whitespace(language, &token))
  }

  #[must_use]
  pub fn dedent(language: &Language, node: &SyntaxNode) -> String {
    if language.layouts.is_empty() {
      return node.to_string();
    }

    let root = node.ancestors().last().unwrap_or_else(|| node.clone());

    let text = root.to_string();

    let indentation =
      Self::indentation(&text, usize::from(node.text_range().start()));

    node
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .map(|token| {
        if !language.trivia(token.kind()) {
          return token.text().to_owned();
        }

        token
          .text()
          .split_inclusive('\n')
          .enumerate()
          .map(|(index, line)| {
            if index == 0 {
              line
            } else {
              line.strip_prefix(indentation).unwrap_or(line)
            }
          })
          .collect()
      })
      .collect()
  }

  pub fn delete(&mut self, element: impl Into<SyntaxElement>) {
    self.deletions.push(element.into());
  }

  fn deletion(
    language: &Language,
    first: &SyntaxToken,
    last: &SyntaxToken,
  ) -> Range<usize> {
    let previous =
      iter::successors(first.prev_token(), SyntaxToken::prev_token)
        .find(|token| !token.text().is_empty())
        .filter(|token| Self::whitespace(language, token));

    let next = iter::successors(last.next_token(), SyntaxToken::next_token)
      .find(|token| !token.text().is_empty())
      .filter(|token| Self::whitespace(language, token));

    let start = usize::from(first.text_range().start());

    let end = usize::from(last.text_range().end());

    let newline = next.as_ref().and_then(|next| {
      ["\r\n", "\n"]
        .into_iter()
        .find(|newline| next.text().starts_with(newline))
    });

    let Some(previous) = previous else {
      let end = match (&next, newline) {
        (Some(next), None) => usize::from(next.text_range().end()),
        _ => end + newline.map_or(0, str::len),
      };

      return start..end;
    };

    let indentation = previous.text().rfind('\n').map_or(0, |index| index + 1);

    usize::from(previous.text_range().start()) + indentation
      ..end + newline.map_or(0, str::len)
  }

  fn deletions(&self, language: &Language) -> Vec<Edit> {
    let mut elements = self.deletions.clone();

    elements.sort_by_key(|element| element.text_range().start());

    let mut edits = Vec::new();

    let mut groups = Vec::<(SyntaxToken, SyntaxToken)>::new();

    for element in elements {
      let (Some(first), Some(last)) = (match &element {
        NodeOrToken::Node(node) => (node.first_token(), node.last_token()),
        NodeOrToken::Token(token) => (Some(token.clone()), Some(token.clone())),
      }) else {
        edits.push(Edit {
          range: Self::range(&element),
          text: String::new(),
        });
        continue;
      };

      match groups.last_mut() {
        Some((_, end)) if Self::adjacent(language, end, &first) => {
          if last.text_range().end() > end.text_range().end() {
            *end = last;
          }
        }
        _ => groups.push((first, last)),
      }
    }

    edits.extend(groups.iter().map(|(first, last)| Edit {
      range: Self::deletion(language, first, last),
      text: String::new(),
    }));

    edits
  }

  #[must_use]
  pub fn finish(mut self, language: &Language) -> Option<Vec<Edit>> {
    for edit in &mut self.edits {
      if let Some((range, _)) = self
        .nodes
        .iter_mut()
        .find(|(range, _)| *range == edit.range)
      {
        *range = Self::significant(language, &self.root, edit.range.clone());
        edit.range = range.clone();
      }
    }

    if !language.layouts.is_empty() {
      let text = self.root.to_string();

      for (edit, anchor) in self.edits.iter_mut().zip(&self.anchors) {
        let start =
          Self::significant(language, &self.root, anchor.clone()).start;

        edit.text =
          Self::indent(language, &edit.text, Self::indentation(&text, start));
      }
    }

    let deletions = self.deletions(language);

    self.edits.extend(deletions);

    self
      .edits
      .sort_by_key(|edit| (edit.range.start, edit.range.end));

    let mut edits = Vec::<Edit>::new();

    for edit in mem::take(&mut self.edits) {
      match edits.last_mut() {
        Some(last) if last.range.end > edit.range.start => {
          if !last.text.is_empty() || !edit.text.is_empty() {
            return None;
          }

          last.range.end = last.range.end.max(edit.range.end);
        }
        _ => edits.push(edit),
      }
    }

    self.parenthesize(language, edits)
  }

  fn indent(language: &Language, text: &str, indentation: &str) -> String {
    let breaks = language
      .lex(text)
      .into_iter()
      .filter(|lexeme| language.trivia(lexeme.kind))
      .flat_map(|lexeme| {
        text[lexeme.range.clone()]
          .match_indices('\n')
          .map(move |(offset, _)| lexeme.range.start + offset + 1)
      })
      .collect::<Vec<usize>>();

    let mut indented = String::new();

    let mut start = 0;

    for end in breaks {
      indented.push_str(&text[start..end]);

      let line = text[end..].split('\n').next().unwrap_or_default();

      if !line.trim().is_empty() {
        indented.push_str(indentation);
      }

      start = end;
    }

    indented.push_str(&text[start..]);

    indented
  }

  fn indentation(text: &str, position: usize) -> &str {
    let start = text[..position]
      .rfind('\n')
      .map_or(0, |newline| newline + 1);

    let line = &text[start..position];

    &line[..line.len() - line.trim_start().len()]
  }

  pub fn insert_after(
    &mut self,
    element: impl Into<SyntaxElement>,
    text: impl Splice,
  ) {
    let range = Self::range(&element.into());

    self.push(range.end..range.end, range, text);
  }

  pub fn insert_before(
    &mut self,
    element: impl Into<SyntaxElement>,
    text: impl Splice,
  ) {
    let range = Self::range(&element.into());

    self.push(range.start..range.start, range, text);
  }

  #[must_use]
  pub fn new(root: SyntaxNode) -> Self {
    Self {
      anchors: Vec::new(),
      deletions: Vec::new(),
      edits: Vec::new(),
      nodes: Vec::new(),
      root,
    }
  }

  fn parenthesize(
    &self,
    language: &Language,
    mut edits: Vec<Edit>,
  ) -> Option<Vec<Edit>> {
    let mut text = self.root.to_string();

    for edit in edits.iter().rev() {
      edit.apply(&mut text);
    }

    let mut delta = 0;

    let starts = edits
      .iter()
      .map(|edit| {
        let start = edit.range.start.saturating_add_signed(delta);

        delta += edit.text.len().cast_signed() - edit.range.len().cast_signed();

        start
      })
      .collect::<Vec<usize>>();

    let brackets = [(" ", ""), ("", " "), (" ", " ")]
      .into_iter()
      .map(|(open, close)| (open.to_owned(), close.to_owned()))
      .chain(Search::brackets(language))
      .collect::<Vec<(String, String)>>();

    for (edit, start) in edits.iter_mut().zip(starts).rev() {
      let Some((_, node)) = self
        .nodes
        .iter()
        .find(|(range, _)| *range == edit.range)
        .filter(|_| !edit.text.is_empty())
      else {
        continue;
      };

      let Some(parent) =
        Search::element(language, &self.root, node.text_range().into())
          .map(|element| element.parent().map(|parent| parent.kind()))
      else {
        continue;
      };

      let range = start..start + edit.text.len();

      let placed = |text: &str, range: Range<usize>| {
        let parse = language.parse(text);

        parse.errors.is_empty()
          && Search::element(language, &parse.syntax(), range).is_some_and(
            |element| element.parent().map(|parent| parent.kind()) == parent,
          )
      };

      if placed(&text, range.clone()) {
        continue;
      }

      let (open, close) = brackets.iter().find(|(open, close)| {
        let wrapped = format!(
          "{}{open}{}{close}{}",
          &text[..range.start],
          &text[range.clone()],
          &text[range.end..],
        );

        placed(&wrapped, range.start..range.end + open.len() + close.len())
      })?;

      text.insert_str(range.end, close);
      text.insert_str(range.start, open);

      edit.text = format!("{open}{}{close}", edit.text);
    }

    language.valid(&text).then_some(edits)
  }

  fn push(
    &mut self,
    range: Range<usize>,
    anchor: Range<usize>,
    text: impl Splice,
  ) {
    self.anchors.push(anchor);

    self.edits.push(Edit {
      range,
      text: text.splice(),
    });
  }

  fn range(element: &SyntaxElement) -> Range<usize> {
    element.text_range().into()
  }

  pub fn replace(
    &mut self,
    element: impl Into<SyntaxElement>,
    text: impl Splice,
  ) {
    let element = element.into();

    let range = Self::range(&element);

    if let Some(node) = element.as_node() {
      self.nodes.push((range.clone(), node.clone()));
    }

    self.push(range.clone(), range, text);
  }

  fn significant(
    language: &Language,
    root: &SyntaxNode,
    range: Range<usize>,
  ) -> Range<usize> {
    let mut tokens = root
      .descendants_with_tokens()
      .filter_map(NodeOrToken::into_token)
      .filter(|token| {
        let token = Range::<usize>::from(token.text_range());
        range.start <= token.start && token.end <= range.end
      })
      .filter(|token| !Self::whitespace(language, token));

    let Some(first) = tokens.next() else {
      return range;
    };

    let last = tokens.last().unwrap_or_else(|| first.clone());

    usize::from(first.text_range().start())
      ..usize::from(last.text_range().end())
  }

  fn whitespace(language: &Language, token: &SyntaxToken) -> bool {
    language.trivia(token.kind())
      && token.text().chars().all(char::is_whitespace)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn parenthesize() {
    let language = r"
      grammar foo;
      token name = /[a-z]+/;
      trivia space = /\s+/;
      Expr =
        | Add: Expr '+' Expr @prec(1, left)
        | Mul: Expr '*' Expr @prec(2, left)
        | Group: '(' Expr ')'
        | Name: name;
    "
    .parse::<Language>()
    .unwrap();

    let root = language.parse("a * b").syntax();

    let name = root.descendants().find(|node| node.text() == "a").unwrap();

    let mut editor = SyntaxEditor::new(root);

    editor.replace(name, "c + d");

    assert_eq!(
      editor.finish(&language),
      Some(vec![Edit {
        range: 0..1,
        text: "(c + d)".into(),
      }]),
    );
  }

  #[test]
  fn replace() {
    #[track_caller]
    fn case(text: &str, node: &str, replacement: &str, expected: Option<&str>) {
      let language = r"
        grammar foo;
        token bar = /[a-z]+/;
        trivia space = /\s+/;
        Baz = Qux*;
        Qux = Corge: bar Grault | Garply: bar Waldo;
        Grault = '(' bar ')';
        Waldo = '!'?;
      "
      .parse::<Language>()
      .unwrap();

      let root = language.parse(text).syntax();

      let node = root
        .descendants()
        .find(|other| other.text() == node)
        .unwrap();

      let mut editor = SyntaxEditor::new(root.clone());

      editor.replace(node, replacement);

      let actual = editor.finish(&language).map(|edits| {
        let mut text = root.to_string();

        for edit in edits.iter().rev() {
          edit.apply(&mut text);
        }

        text
      });

      assert_eq!(actual.as_deref(), expected);
    }

    case("a b", "a ", "c", Some("c b"));
    case("a!b", "a!", "c", Some("c b"));
    case("a b", "b", "(c)", None);
    case(" a", "a", "c", Some(" c"));
  }

  #[test]
  fn finish() {
    #[track_caller]
    fn case(
      text: &str,
      edit: impl FnOnce(&mut SyntaxEditor, &[SyntaxToken]),
      expected: Option<&str>,
    ) {
      let language =
        r"grammar foo; token bar = /[a-z]+/; trivia space = /\s+/; Baz = bar+;"
          .parse::<Language>()
          .unwrap();

      let root = language.parse(text).syntax();

      let tokens = root
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !language.trivia(token.kind()))
        .collect::<Vec<SyntaxToken>>();

      let mut editor = SyntaxEditor::new(root.clone());

      edit(&mut editor, &tokens);

      let actual = editor.finish(&language).map(|edits| {
        let mut text = root.to_string();

        for edit in edits.iter().rev() {
          edit.apply(&mut text);
        }

        text
      });

      assert_eq!(actual.as_deref(), expected);
    }

    case(
      "a b c",
      |editor, tokens| editor.replace(tokens[0].clone(), "d"),
      Some("d b c"),
    );
    case(
      "a b c",
      |editor, tokens| editor.insert_after(tokens[0].clone(), " d"),
      Some("a d b c"),
    );
    case(
      "a b c",
      |editor, tokens| {
        editor.replace(tokens[1].clone(), "e");
        editor.insert_before(tokens[1].clone(), "d ");
      },
      Some("a d e c"),
    );
    case(
      "a b c",
      |editor, tokens| editor.delete(tokens[0].clone()),
      Some("b c"),
    );
    case(
      "a b c",
      |editor, tokens| editor.delete(tokens[1].clone()),
      Some("a c"),
    );
    case(
      "a b c",
      |editor, tokens| editor.delete(tokens[2].clone()),
      Some("a b"),
    );
    case(
      "a\n  b\nc",
      |editor, tokens| editor.delete(tokens[1].clone()),
      Some("a\nc"),
    );
    case(
      "a b c",
      |editor, tokens| {
        editor.delete(tokens[0].clone());
        editor.delete(tokens[1].clone());
      },
      Some("c"),
    );
    case(
      "a b c",
      |editor, tokens| {
        for token in tokens {
          editor.delete(token.clone());
        }
      },
      None,
    );
    case(
      "a b c",
      |editor, tokens| {
        editor.delete(tokens[1].clone());
        editor.replace(tokens[1].clone(), "d");
      },
      None,
    );
  }

  #[test]
  fn indent() {
    #[track_caller]
    fn case(
      text: &str,
      node: &str,
      edit: impl FnOnce(&mut SyntaxEditor, &SyntaxNode),
      expected: &str,
    ) {
      let language = r#"
        grammar foo;
        layout indent: indent;
        layout dedent: dedent;
        layout newline: newline;
        token bar = /[a-z]+/;
        token baz = /"[^"]*"/;
        trivia space = /[ \n]+/;
        Baz = Qux*;
        Qux = bar newline | baz newline | bar ':' newline indent Qux+ dedent;
      "#
      .parse::<Language>()
      .unwrap();

      let root = language.parse(text).syntax();

      let node = root
        .descendants()
        .find(|other| other.text() == node)
        .unwrap();

      let mut editor = SyntaxEditor::new(root.clone());

      edit(&mut editor, &node);

      let mut text = root.to_string();

      for edit in editor.finish(&language).unwrap().iter().rev() {
        edit.apply(&mut text);
      }

      assert_eq!(text, expected);
    }

    case(
      "a:\n  b\n  c\n",
      "b",
      |editor, node| editor.replace(node.clone(), "d:\n  e\n\n  f"),
      "a:\n  d:\n    e\n\n    f\n  c\n",
    );
    case(
      "a:\n  b\n  c\n",
      "b",
      |editor, node| editor.insert_after(node.clone(), "\nd:\n  e"),
      "a:\n  b\n  d:\n    e\n  c\n",
    );
    case(
      "a:\n  b\n  c\n",
      "b",
      |editor, node| editor.replace(node.clone(), "\"d\ne\""),
      "a:\n  \"d\ne\"\n  c\n",
    );
    case(
      "a:\n  b",
      "a:\n  b",
      |editor, node| editor.insert_after(node.clone(), "\nc"),
      "a:\n  b\nc",
    );
  }
}
