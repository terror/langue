use super::*;

pub(crate) struct LarkGrammar<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
  pub(crate) language: &'a Language,
}

impl<'src> LarkGrammar<'_, 'src> {
  fn bounded(&self, text: &str) -> Option<String> {
    let followers = (' '..='~')
      .chain(['\t', '\n'])
      .filter(|&follower| self.continues(text, follower))
      .collect::<Vec<char>>();

    let unicode = ['\u{a0}', 'ä', 'π', '—', '一']
      .into_iter()
      .any(|follower| self.continues(text, follower));

    if followers.is_empty() && !unicode {
      return None;
    }

    let mut class = String::new();

    let mut i = 0;

    while i < followers.len() {
      let start = followers[i];

      let mut end = start;

      while i + 1 < followers.len()
        && u32::from(followers[i + 1]) == u32::from(end) + 1
      {
        i += 1;
        end = followers[i];
      }

      class.push_str(&Self::escape(start));

      if end != start {
        class.push('-');
        class.push_str(&Self::escape(end));
      }

      i += 1;
    }

    if unicode {
      class.push_str("\\x80-\\U0010ffff");
    }

    Some(format!("{}(?![{class}])", Self::escaped(text)))
  }

  fn continues(&self, text: &str, follower: char) -> bool {
    let extended = format!("{text}{follower}");
    self
      .language
      .lex(&extended)
      .first()
      .is_some_and(|lexeme| lexeme.range.end > text.len())
  }

  fn escape(character: char) -> String {
    match character {
      '\t' => "\\t".into(),
      '\n' => "\\n".into(),
      c if c.is_ascii_alphanumeric() => c.into(),
      c => format!("\\{c}"),
    }
  }

  fn escaped(text: &str) -> String {
    text.chars().map(Self::escape).collect()
  }

  fn expression(
    &self,
    expression: &Expression<'src>,
    end: bool,
  ) -> LarkExpression {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        self.expression(expression, end)
      }
      Expression::Choice(expressions) => LarkExpression::choice(
        &expressions
          .iter()
          .map(|expression| self.expression(expression, end))
          .collect::<Vec<LarkExpression>>(),
      ),
      Expression::Eof(_) if end => LarkExpression::Empty,
      Expression::Eof(_) => LarkExpression::Never,
      Expression::Literal(token) => {
        LarkExpression::Text(self.literal(&token.unescape()))
      }
      Expression::Name(token) => LarkExpression::Text(self.name(token.text)),
      Expression::Repetition {
        expression,
        operator,
      } => self.expression(expression, false).repeat(operator.text),
      Expression::Sequence(expressions) => LarkExpression::sequence(
        expressions
          .iter()
          .enumerate()
          .map(|(i, expression)| {
            self.expression(expression, end && i + 1 == expressions.len())
          })
          .collect(),
      ),
    }
  }

  fn first_match_shorter(contents: &str) -> bool {
    let build = |kind: MatchKind| {
      dense::Builder::new()
        .configure(
          dense::Config::new()
            .dfa_size_limit(Some(1 << 20))
            .match_kind(kind)
            .start_kind(StartKind::Anchored),
        )
        .build(contents)
        .ok()
    };

    let (Some(first), Some(longest)) =
      (build(MatchKind::LeftmostFirst), build(MatchKind::All))
    else {
      return false;
    };

    let start = start::Config::new().anchored(Anchored::Yes);

    let (Ok(first_start), Ok(longest_start)) =
      (first.start_state(&start), longest.start_state(&start))
    else {
      return false;
    };

    let mut pending = vec![(first_start, longest_start)];

    let mut seen = HashSet::new();

    while let Some((first_state, longest_state)) = pending.pop() {
      if !seen.insert((first_state, longest_state)) {
        continue;
      }

      let end = (
        first.next_eoi_state(first_state),
        longest.next_eoi_state(longest_state),
      );

      for (first_state, longest_state) in [(first_state, longest_state), end] {
        if longest.is_match_state(longest_state)
          && !first.is_match_state(first_state)
        {
          return true;
        }
      }

      for byte in u8::MIN..=u8::MAX {
        let next = (
          first.next_state(first_state, byte),
          longest.next_state(longest_state, byte),
        );

        if !longest.is_dead_state(next.1) {
          pending.push(next);
        }
      }
    }

    false
  }

  fn literal(&self, text: &str) -> String {
    self
      .bounded(text)
      .map_or_else(|| quote(text, '"'), |pattern| format!("/{pattern}/"))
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

  fn terminal(name: &str) -> String {
    format!("T_{}", name.to_ascii_uppercase())
  }
}

impl Emit for LarkGrammar<'_, '_> {
  fn emit(
    context: &Context<'_, '_>,
    language: &Language,
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    if let Some(mode) = context.grammar().modes.first() {
      return Err(vec![Diagnostic::new(
        "cannot export grammars with lexer modes to Lark",
        mode.range(),
      )]);
    }

    let diagnostics = context
      .grammar()
      .tokens
      .iter()
      .filter(|token| Self::first_match_shorter(token.regex.contents()))
      .map(|token| {
        Diagnostic::new(
          "cannot export regexes whose first match is shorter than their longest match to Lark",
          token.regex.range(),
        )
      })
      .collect::<Vec<Diagnostic>>();

    if !diagnostics.is_empty() {
      return Err(diagnostics);
    }

    Ok(vec![Artifact::new(
      "grammar.lark",
      LarkGrammar { context, language },
    )])
  }
}

impl Display for LarkGrammar<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    if let Some(entry) = grammar.entry() {
      writeln!(f, "start: {}", Self::rule(entry.name.text))?;
    }

    for rule in &grammar.rules {
      let end = grammar
        .entry()
        .is_some_and(|entry| entry.name.text == rule.name.text);

      let alternatives = rule
        .alternatives
        .iter()
        .filter_map(|alternative| {
          match self.expression(&alternative.expression, end) {
            LarkExpression::Empty => Some(String::new()),
            LarkExpression::Never => None,
            LarkExpression::Text(text) => Some(text),
          }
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
      let keywords = self.language.keywords(token);

      if keywords.is_empty() {
        writeln!(
          f,
          "{}: {}",
          Self::terminal(token.name.text),
          token.regex.text
        )?;
      } else {
        writeln!(
          f,
          "{}: /(?!{})(?:{})/",
          Self::terminal(token.name.text),
          keywords
            .iter()
            .map(|keyword| {
              self
                .bounded(keyword)
                .unwrap_or_else(|| Self::escaped(keyword))
            })
            .collect::<Vec<String>>()
            .join("|"),
          token.regex.contents(),
        )?;
      }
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
  fn bounded() {
    let grammar =
      Parser::parse(r"grammar foo; token foo = /\w+/; Bar = 'bar' foo;")
        .unwrap();

    let context = Context::new(&grammar);

    assert_eq!(
      LarkGrammar {
        context: &context,
        language: &Language::new(&context).unwrap(),
      }
      .bounded("bar")
      .unwrap(),
      r"bar(?![0-9A-Z\_a-z\x80-\U0010ffff])",
    );
  }

  #[test]
  fn display() {
    let grammar = Parser::parse(
      r#"
        grammar foo;
        token name = /[a-z-]+/;
        trivia space = /\s+/;
        Items = Item eof;
        Item = | Pair: name '=' name | Quoted: '"' | Keyword: 'bar' | Empty: eof;
      "#,
    )
    .unwrap();

    let context = Context::new(&grammar);

    assert_eq!(
      LarkGrammar {
        context: &context,
        language: &Language::new(&context).unwrap(),
      }
      .to_string(),
      indoc! {r#"
        start: r_items
        r_items: r_item
        r_item: T_NAME "=" T_NAME | "\"" | /bar(?![\-a-z])/
        T_NAME: /(?!bar(?![\-a-z]))(?:[a-z-]+)/
        T_SPACE: /\s+/
        %ignore T_SPACE
      "#},
    );
  }

  #[test]
  fn first_match_shorter() {
    #[track_caller]
    fn case(contents: &str, expected: bool) {
      assert_eq!(LarkGrammar::first_match_shorter(contents), expected);
    }

    case("foo|foobar", true);
    case("foobar|foo", false);
    case("foo(bar)?", false);
    case("foo(bar)??", true);
    case("[a-z]+", false);
  }

  #[test]
  fn keywords() {
    let grammar =
      Parser::parse("grammar foo; token foo = /[=!]+/; Bar = foo '=';")
        .unwrap();

    let context = Context::new(&grammar);

    assert_eq!(
      Language::new(&context)
        .unwrap()
        .keywords(&grammar.tokens[0]),
      vec!["="],
    );
  }
}
