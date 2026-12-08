use super::*;

const END: &str = ">>>>>>> theirs\n";

#[derive(Default)]
pub(crate) struct Assembly {
  pub(crate) conflicts: usize,
  pub(crate) text: String,
  pub(crate) tokens: Vec<(SyntaxKind, String)>,
}

impl Assembly {
  pub(crate) fn append(&mut self, fragment: &str) {
    let fragment = if self.text.ends_with(END) {
      fragment.strip_prefix('\n').unwrap_or(fragment)
    } else {
      fragment
    };

    self.text.push_str(fragment);
  }

  pub(crate) fn conflict(&mut self, ours: &[Piece], theirs: &[Piece]) {
    let leading = ours.first().map_or("", |piece| piece.leading.as_str());

    if let Some((indentation, _)) = leading.rsplit_once('\n') {
      self.append(&format!("{indentation}\n"));
    }

    let join = |pieces: &[Piece]| {
      pieces
        .iter()
        .enumerate()
        .map(|(index, piece)| {
          if index == 0 {
            piece.element.to_string()
          } else {
            piece.text()
          }
        })
        .collect::<String>()
    };

    self.text.push_str("<<<<<<< ours\n");
    self.text.push_str(&join(ours));
    self.text.push_str("\n=======\n");
    self.text.push_str(&join(theirs));
    self.text.push('\n');
    self.text.push_str(END);

    self.conflicts += 1;
  }

  pub(crate) fn extend(&mut self, leading: &str, other: Self) {
    self.append(leading);
    self.text.push_str(&other.text);
    self.tokens.extend(other.tokens);
    self.conflicts += other.conflicts;
  }

  pub(crate) fn line_start(&self, start: bool, leading: Option<&str>) -> bool {
    leading.is_some_and(|leading| leading.contains('\n'))
      || (self.text.is_empty() && start)
      || self.text.ends_with('\n')
  }

  pub(crate) fn push(
    &mut self,
    language: &Language,
    leading: &str,
    element: &SyntaxElement,
  ) {
    self.append(&format!("{leading}{element}"));

    let tokens = match element {
      NodeOrToken::Node(node) => node
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .collect::<Vec<SyntaxToken>>(),
      NodeOrToken::Token(token) => vec![token.clone()],
    };

    self.tokens.extend(
      tokens
        .into_iter()
        .filter(|token| !language.trivia(token.kind()))
        .map(|token| (token.kind(), token.text().to_owned())),
    );
  }
}
