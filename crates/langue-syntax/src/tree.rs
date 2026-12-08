use super::*;

pub(crate) trait Tree {
  fn tree(&self) -> String;
}

impl Tree for Alternative<'_> {
  fn tree(&self) -> String {
    let expression = if self.annotations.is_empty() {
      self.expression.tree()
    } else {
      format!("({} {})", join(&self.annotations), self.expression.tree())
    };

    match self.label {
      Some(label) => format!("{}:{expression}", label.text),
      None => expression,
    }
  }
}

impl Tree for Annotation<'_> {
  fn tree(&self) -> String {
    if self.arguments.is_empty() {
      return format!("@{}", self.name.text);
    }

    format!(
      "@{}({})",
      self.name.text,
      self
        .arguments
        .iter()
        .map(|argument| {
          let values = argument
            .values
            .iter()
            .map(|atom| atom.text)
            .collect::<Vec<&str>>()
            .join(" | ");

          match argument.key {
            Some(key) => format!("{}: {values}", key.text),
            None => values,
          }
        })
        .collect::<Vec<String>>()
        .join(", "),
    )
  }
}

impl Tree for Expression<'_> {
  fn tree(&self) -> String {
    match self {
      Self::Annotated {
        annotations,
        expression,
      } => format!("({} {})", join(annotations), expression.tree()),
      Self::Choice(expressions) => format!("(| {})", join(expressions)),
      Self::Eof(token) | Self::Literal(token) | Self::Name(token) => {
        token.text.into()
      }
      Self::Field { expression, name } => {
        format!("{}:{}", name.text, expression.tree())
      }
      Self::Repetition {
        expression,
        operator,
      } => format!("({} {})", operator.text, expression.tree()),
      Self::Sequence(expressions) => format!("({})", join(expressions)),
    }
  }
}

impl Tree for Grammar<'_> {
  fn tree(&self) -> String {
    let mut items = vec!["grammar".to_owned()];

    items.extend(
      self
        .imports
        .iter()
        .map(|import| format!("(import {})", import.path.text)),
    );

    items.extend(self.languages.iter().map(|language| {
      format!("(language {} {})", language.name.text, language.path.text)
    }));
    items.extend(self.kinds.iter().map(Tree::tree));
    items.extend(self.layouts.iter().map(|layout| {
      format!("(layout {} {})", layout.name.text, layout.layout)
    }));
    items.extend(self.modes.iter().map(Tree::tree));
    items.extend(self.indent.map(|width| format!("(indent {})", width.text)));
    items.extend(self.tokens.iter().map(Tree::tree));
    items.extend(self.rules.iter().map(Tree::tree));

    format!("({})", items.join(" "))
  }
}

impl Tree for KindDeclaration<'_> {
  fn tree(&self) -> String {
    let mut items = vec![
      "kind".to_owned(),
      self.name.text.to_owned(),
      self.visibility.to_string(),
    ];

    items.extend(self.annotations.iter().map(Tree::tree));

    format!("({})", items.join(" "))
  }
}

impl Tree for ModeDeclaration<'_> {
  fn tree(&self) -> String {
    let mut items = vec!["mode".to_owned(), self.name.text.to_owned()];

    items.extend(self.annotations.iter().map(Tree::tree));

    format!("({})", items.join(" "))
  }
}

impl Tree for Rule<'_> {
  fn tree(&self) -> String {
    let mut items = vec!["rule".to_owned(), self.name.text.to_owned()];

    items.extend(self.annotations.iter().map(Tree::tree));

    items.push(match self.alternatives.as_slice() {
      [alternative] => alternative.tree(),
      alternatives => format!("(| {})", join(alternatives)),
    });

    format!("({})", items.join(" "))
  }
}

impl Tree for TokenDeclaration<'_> {
  fn tree(&self) -> String {
    let mut items = vec![
      if self.trivia { "trivia" } else { "token" }.to_owned(),
      self.name.text.to_owned(),
    ];

    items.extend(self.annotations.iter().map(Tree::tree));

    format!("({})", items.join(" "))
  }
}

fn join(items: &[impl Tree]) -> String {
  items
    .iter()
    .map(Tree::tree)
    .collect::<Vec<String>>()
    .join(" ")
}
