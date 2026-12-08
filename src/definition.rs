use super::*;

#[derive(Debug)]
pub(crate) struct Definition {
  pub(crate) kind: usize,
  pub(crate) name: String,
  pub(crate) node: Range<usize>,
  pub(crate) range: Range<usize>,
  pub(crate) scope: usize,
  pub(crate) token: SyntaxKind,
}

impl Definition {
  pub(crate) fn exported(&self, language: &Language) -> bool {
    self.scope == 0 && self.kind(language).exported
  }

  pub(crate) fn kind<'a>(&self, language: &'a Language) -> &'a Kind {
    &language.kinds[self.kind]
  }

  fn removal(&self, language: &Language, parse: &Parse) -> Option<Edit> {
    let bindings = parse
      .bindings
      .keys()
      .filter(|offset| self.node.contains(offset))
      .count();

    if bindings > 1 {
      return None;
    }

    let edit = Edit {
      range: self.node.clone(),
      text: String::new(),
    };

    let mut text = parse.syntax().to_string();

    edit.apply(&mut text);

    language.parse(&text).errors.is_empty().then_some(edit)
  }

  pub(crate) fn unused(
    &self,
    language: &Language,
    parse: &Parse,
  ) -> Diagnostic {
    let kind = &self.kind(language).name;

    let diagnostic = Diagnostic {
      severity: Severity::Warning,
      ..Diagnostic::new(
        format!("unused {kind} `{}`", self.name),
        self.range.clone(),
      )
    }
    .tag(Tag::Unnecessary);

    match self.removal(language, parse) {
      Some(edit) => diagnostic
        .fix(format!("Remove unused {kind} `{}`", self.name), vec![edit]),
      None => diagnostic,
    }
  }

  pub(crate) fn visible(&self, language: &Language, offset: usize) -> bool {
    self.kind(language).visibility == Visibility::Hoisted
      || self.node.end <= offset
  }
}
