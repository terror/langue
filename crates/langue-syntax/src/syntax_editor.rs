use super::*;

#[derive(Debug)]
pub struct SyntaxEditor {
  edits: Vec<Edit>,
  root: SyntaxNode,
}

impl SyntaxEditor {
  pub fn delete(&mut self, element: impl Into<SyntaxElement>) {
    self.replace(element, "");
  }

  #[must_use]
  pub fn finish(mut self, language: &Language) -> Option<Vec<Edit>> {
    self
      .edits
      .sort_by_key(|edit| (edit.range.start, edit.range.end));

    let overlapping = self
      .edits
      .windows(2)
      .any(|pair| pair[0].range.end > pair[1].range.start);

    if overlapping {
      return None;
    }

    let mut text = self.root.to_string();

    for edit in self.edits.iter().rev() {
      edit.apply(&mut text);
    }

    language
      .parse(&text)
      .errors
      .is_empty()
      .then_some(self.edits)
  }

  pub fn insert_after(
    &mut self,
    element: impl Into<SyntaxElement>,
    text: impl Splice,
  ) {
    let end = Self::range(&element.into()).end;

    self.push(end..end, text);
  }

  pub fn insert_before(
    &mut self,
    element: impl Into<SyntaxElement>,
    text: impl Splice,
  ) {
    let start = Self::range(&element.into()).start;

    self.push(start..start, text);
  }

  #[must_use]
  pub fn new(root: SyntaxNode) -> Self {
    Self {
      edits: Vec::new(),
      root,
    }
  }

  fn push(&mut self, range: Range<usize>, text: impl Splice) {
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
    let range = Self::range(&element.into());

    self.push(range, text);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn finish() {
    #[track_caller]
    fn case(
      edit: impl FnOnce(&mut SyntaxEditor, &[SyntaxToken]),
      expected: Option<&str>,
    ) {
      let language =
        r"grammar foo; token bar = /[a-z]+/; trivia space = /\s+/; Baz = bar+;"
          .parse::<Language>()
          .unwrap();

      let root = language.parse("a b").syntax();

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
      |editor, tokens| editor.replace(tokens[0].clone(), "c"),
      Some("c b"),
    );
    case(
      |editor, tokens| editor.delete(tokens[1].clone()),
      Some("a "),
    );
    case(
      |editor, tokens| editor.insert_after(tokens[0].clone(), " c"),
      Some("a c b"),
    );
    case(
      |editor, tokens| {
        editor.replace(tokens[1].clone(), "d");
        editor.insert_before(tokens[1].clone(), "c ");
      },
      Some("a c d"),
    );
    case(
      |editor, tokens| {
        editor.delete(tokens[0].clone());
        editor.delete(tokens[1].clone());
      },
      None,
    );
    case(
      |editor, tokens| {
        editor.delete(tokens[0].parent().unwrap());
        editor.replace(tokens[1].clone(), "c");
      },
      None,
    );
  }
}
