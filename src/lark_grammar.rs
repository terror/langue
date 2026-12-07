use super::*;

pub(crate) struct LarkGrammar<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
}

impl<'src> LarkGrammar<'_, 'src> {
  fn choice(&self, expressions: &[Expression<'src>]) -> Option<String> {
    let choices = expressions
      .iter()
      .map(|expression| self.expression(expression))
      .collect::<Vec<Option<String>>>();

    let nonempty = choices.iter().flatten().cloned().collect::<Vec<String>>();

    if nonempty.is_empty() {
      None
    } else if nonempty.len() < choices.len() {
      Some(format!("({})?", nonempty.join(" | ")))
    } else {
      Some(format!("({})", nonempty.join(" | ")))
    }
  }

  fn expression(&self, expression: &Expression<'src>) -> Option<String> {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => self.expression(expression),
      Expression::Choice(expressions) => self.choice(expressions),
      Expression::Eof(_) => None,
      Expression::Literal(token) => Some(Self::string(&token.unescape())),
      Expression::Name(token) => Some(self.name(token.text)),
      Expression::Repetition {
        expression,
        operator,
      } => Some(format!(
        "({}){}",
        self.expression(expression)?,
        operator.text
      )),
      Expression::Sequence(expressions) => {
        let elements = expressions
          .iter()
          .filter_map(|expression| self.expression(expression))
          .collect::<Vec<String>>();

        (!elements.is_empty()).then(|| elements.join(" "))
      }
    }
  }

  fn name(&self, name: &str) -> String {
    if self.context.rule(name).is_some() {
      Self::rule(name)
    } else {
      Self::terminal(name)
    }
  }

  fn rule(name: &str) -> String {
    format!("r_{}", name.to_ascii_lowercase())
  }

  fn string(text: &str) -> String {
    let mut string = String::from('"');

    for character in text.chars() {
      match character {
        '"' | '\\' => {
          string.push('\\');
          string.push(character);
        }
        '\n' => string.push_str("\\n"),
        '\r' => string.push_str("\\r"),
        '\t' => string.push_str("\\t"),
        _ => string.push(character),
      }
    }

    string.push('"');

    string
  }

  fn terminal(name: &str) -> String {
    format!("T_{}", name.to_ascii_uppercase())
  }
}

impl Display for LarkGrammar<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    if let Some(entry) = grammar.entry() {
      writeln!(f, "start: {}", Self::rule(entry.name.text))?;
    }

    for rule in &grammar.rules {
      let alternatives = rule
        .alternatives
        .iter()
        .map(|alternative| {
          self.expression(&alternative.expression).unwrap_or_default()
        })
        .collect::<Vec<String>>();

      writeln!(
        f,
        "{}: {}",
        Self::rule(rule.name.text),
        alternatives.join(" | ")
      )?;
    }

    for token in &grammar.tokens {
      writeln!(
        f,
        "{}: {}",
        Self::terminal(token.name.text),
        token.regex.text
      )?;
    }

    for token in grammar.tokens.iter().filter(|token| token.trivia) {
      writeln!(f, "%ignore {}", Self::terminal(token.name.text))?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn display() {
    let grammar = Parser::parse(
      r#"
        grammar foo;
        token name = /[a-z]+/;
        trivia space = /\s+/;
        Items = Item* eof;
        Item = | Pair: name '=' name | Quoted: '"' | Empty: eof;
      "#,
    )
    .unwrap();

    assert_eq!(
      LarkGrammar {
        context: &Context::new(&grammar),
      }
      .to_string(),
      indoc! {r#"
        start: r_items
        r_items: (r_item)*
        r_item: T_NAME "=" T_NAME | "\"" | 
        T_NAME: /[a-z]+/
        T_SPACE: /\s+/
        %ignore T_SPACE
      "#},
    );
  }
}
