use super::*;

const WORD: &str = r"\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\p{Join_Control}";

pub(crate) struct TreeSitterGrammar<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
  pub(crate) eof: bool,
  pub(crate) language: &'a Language,
  pub(crate) scanned: bool,
}

impl<'src> TreeSitterGrammar<'_, 'src> {
  fn alternative(&self, alternative: &Alternative<'src>) -> Option<String> {
    let expression = self.nonempty(&alternative.expression)?;

    match alternative.precedence() {
      Some((Fixity::Left | Fixity::Postfix, precedence)) => {
        Some(format!("prec.left({precedence}, {expression})"))
      }
      Some((Fixity::Prefix | Fixity::Right, precedence)) => {
        Some(format!("prec.right({precedence}, {expression})"))
      }
      None => {
        let greedy =
          alternative.expression.any(&|expression| match expression {
            Expression::Annotated { annotations, .. } => {
              annotations.has(AnnotationKind::Greedy)
            }
            Expression::Eof(_) => true,
            _ => false,
          });

        Some(if greedy {
          format!("prec.right({expression})")
        } else {
          expression
        })
      }
    }
  }

  pub(crate) fn artifacts(
    compilation: &Compilation,
  ) -> CompileResult<Vec<Artifact>> {
    let Compilation {
      context, language, ..
    } = compilation;

    let tables = Self::tables(context.grammar(), language)?;

    let scanned = tables.is_some();

    let layouts = Self::layouts(context.grammar());

    let eof = Self::eof(context.grammar());

    let artifact = (scanned || eof || !layouts.is_empty()).then(|| {
      Artifact::new(
        "src/scanner.c",
        TreeSitterScanner {
          comment: LanguageConfiguration {
            grammar: context.grammar(),
            language,
          }
          .line_comment()
          .filter(|comment| comment.is_ascii()),
          eof,
          language,
          layouts,
          name: context.grammar().name.text,
          tables,
        },
      )
    });

    let injections = TreeSitterInjections {
      grammar: context.grammar(),
      language,
    };

    let injections = if injections.injections().is_empty() {
      None
    } else {
      Some(Artifact::new("queries/injections.scm", injections))
    };

    Ok(
      vec![
        Artifact::new(
          "grammar.js",
          TreeSitterGrammar {
            context,
            eof,
            language,
            scanned,
          },
        ),
        Artifact::new(
          "queries/highlights.scm",
          TreeSitterHighlights {
            grammar: context.grammar(),
            language,
          },
        ),
        Artifact::new("queries/locals.scm", TreeSitterLocals { context }),
        Artifact::new("queries/folds.scm", TreeSitterFolds { context }),
        Artifact::new("queries/tags.scm", TreeSitterTags { context }),
        Artifact::json(
          "tree-sitter.json",
          &TreeSitterConfig {
            grammar: context.grammar(),
            language,
          }
          .json(),
        ),
      ]
      .into_iter()
      .chain(injections)
      .chain(artifact)
      .collect(),
    )
  }

  fn call(function: &str, mut arguments: Vec<String>) -> String {
    if arguments.len() == 1 {
      arguments.remove(0)
    } else {
      format!("{function}({})", arguments.join(", "))
    }
  }

  fn conflicts(&self) -> Vec<String> {
    let lookahead = self.context.lookahead();

    let firsts = |sequences: &Sequences| {
      sequences
        .iter()
        .filter_map(|sequence| sequence.as_slice().first().copied())
        .collect::<BTreeSet<TerminalId>>()
    };

    let mut conflicts = Vec::new();

    for rule in &self.context.grammar().rules {
      let continuation = lookahead.continuation(rule);

      for alternative in &rule.alternatives {
        let mut conflict = false;

        lookahead.walk(
          &alternative.expression,
          &continuation,
          &mut |expression, continuation| match expression {
            Expression::Choice(expressions) => {
              let mut seen = BTreeSet::new();

              for expression in expressions {
                let firsts = firsts(&Lookahead::concat(
                  &lookahead.first(expression),
                  continuation,
                ));

                conflict |= !seen.is_disjoint(&firsts);

                seen.extend(firsts);
              }
            }
            Expression::Repetition {
              expression: inner, ..
            } => {
              let enter = firsts(&lookahead.first(inner));
              conflict |= !enter.is_disjoint(&firsts(continuation));
            }
            _ => {}
          },
        );

        if conflict {
          let name = match alternative.label {
            Some(label) => self.label(rule, label.text),
            None => self.reference(rule.name.text),
          };

          if !conflicts.contains(&name) {
            conflicts.push(name);
          }
        }
      }
    }

    conflicts
  }

  fn eof(grammar: &Grammar) -> bool {
    grammar
      .rules
      .iter()
      .flat_map(|rule| &rule.alternatives)
      .any(|alternative| {
        alternative
          .expression
          .any(&|expression| matches!(expression, Expression::Eof(_)))
      })
  }

  fn expression(&self, expression: &Expression<'src>) -> String {
    match expression {
      Expression::Annotated {
        expression: inner, ..
      } => match expression
        .immediate()
        .and_then(|token| self.immediate(token))
      {
        Some(immediate) => immediate,
        None => self.expression(inner),
      },
      Expression::Eof(_) => "$._eof".into(),
      Expression::Literal(token) => quote(&token.unescape(), '\''),
      Expression::Name(token)
        if self.context.nullable().contains(token.text) =>
      {
        format!("optional($.{})", self.reference(token.text))
      }
      Expression::Name(token) => {
        let reference = format!("$.{}", self.reference(token.text));

        let keywords = self.keywords(token.text);

        if keywords.is_empty() {
          return reference;
        }

        Self::call(
          "choice",
          iter::once(reference.clone())
            .chain(keywords.iter().map(|keyword| {
              format!("prec(-1, alias({}, {reference}))", quote(keyword, '\''))
            }))
            .collect(),
        )
      }
      Expression::Choice(expressions) => Self::call(
        "choice",
        expressions
          .iter()
          .map(|expression| self.expression(expression))
          .collect(),
      ),
      Expression::Field { expression, name } => {
        format!("field('{}', {})", name.text, self.expression(expression))
      }
      Expression::Repetition {
        expression,
        operator,
      } => match self.nonempty(expression) {
        Some(inner) => match operator.kind {
          TokenKind::Plus if !expression.nullable(self.context.nullable()) => {
            format!("repeat1({inner})")
          }
          TokenKind::Question => format!("optional({inner})"),
          _ => format!("repeat({inner})"),
        },
        None => "blank()".into(),
      },
      Expression::Sequence(expressions) => Self::call(
        "seq",
        expressions
          .iter()
          .map(|expression| self.expression(expression))
          .collect(),
      ),
    }
  }

  fn immediate(&self, token: Token<'src>) -> Option<String> {
    if self.scanned {
      let index = self.language.patterns.iter().position(
        |(kind, pattern)| match pattern {
          Pattern::Literal(text) => {
            token.kind != TokenKind::Ident && *text == token.unescape()
          }
          Pattern::Regex(_) => {
            token.kind == TokenKind::Ident
              && self.language.name(*kind) == token.text
          }
        },
      )?;

      let (kind, pattern) = &self.language.patterns[index];

      self.language.immediate(*kind)?;

      let alias = match pattern {
        Pattern::Literal(text) => quote(text, '\''),
        Pattern::Regex(_) => format!("$.{}", token.text),
      };

      return Some(format!("alias($._immediate_{index}, {alias})"));
    }

    if token.kind != TokenKind::Ident {
      return Some(format!(
        "token.immediate({})",
        quote(&token.unescape(), '\'')
      ));
    }

    let declaration = self
      .context
      .grammar()
      .tokens
      .iter()
      .find(|declaration| declaration.name.text == token.text)?;

    let regex = Self::regex(declaration.regex.contents())?;

    Some(format!("alias(token.immediate({regex}), $.{})", token.text))
  }

  fn keywords(&self, name: &str) -> Vec<&str> {
    let Some(kind) = self.language.kind(name) else {
      return Vec::new();
    };

    self
      .language
      .patterns
      .iter()
      .filter_map(|(literal, pattern)| match pattern {
        Pattern::Literal(text)
          if self.language.contextual(*literal) == Some(kind) =>
        {
          Some(text.as_str())
        }
        _ => None,
      })
      .collect()
  }

  fn label(&self, rule: &Rule<'src>, label: &str) -> String {
    let shared = self
      .context
      .grammar()
      .rules
      .iter()
      .filter(|other| other.labels().contains(&label))
      .count()
      > 1;

    if shared {
      format!("_{label}_{}", rule.name.text)
    } else {
      label.into()
    }
  }

  fn layouts(grammar: &Grammar) -> Vec<Layout> {
    Layout::VARIANTS
      .iter()
      .copied()
      .filter(|layout| {
        grammar
          .layouts
          .iter()
          .any(|declaration| declaration.layout == *layout)
      })
      .collect()
  }

  fn nonempty(&self, expression: &Expression<'src>) -> Option<String> {
    if !expression.nullable(self.context.nullable()) {
      return Some(self.expression(expression));
    }

    match expression {
      Expression::Annotated { expression, .. } => self.nonempty(expression),
      Expression::Eof(_) => Some("$._eof".into()),
      Expression::Literal(token) | Expression::Name(token) => {
        Some(format!("$.{}", self.reference(token.text)))
      }
      Expression::Choice(expressions) => {
        let choices = expressions
          .iter()
          .filter_map(|expression| self.nonempty(expression))
          .collect::<Vec<String>>();

        (!choices.is_empty()).then(|| Self::call("choice", choices))
      }
      Expression::Field { expression, name } => self
        .nonempty(expression)
        .map(|inner| format!("field('{}', {inner})", name.text)),
      Expression::Repetition {
        expression,
        operator,
      } => self.nonempty(expression).map(|inner| {
        if operator.kind == TokenKind::Question {
          inner
        } else {
          format!("repeat1({inner})")
        }
      }),
      Expression::Sequence(expressions) => {
        let choices = (0..expressions.len())
          .filter_map(|i| {
            let first = self.nonempty(&expressions[i])?;

            Some(Self::call(
              "seq",
              iter::once(first)
                .chain(
                  expressions[i + 1..]
                    .iter()
                    .map(|expression| self.expression(expression)),
                )
                .collect(),
            ))
          })
          .collect::<Vec<String>>();

        (!choices.is_empty()).then(|| Self::call("choice", choices))
      }
    }
  }

  fn perl_class(in_class: bool, character: char) -> Option<String> {
    let class = match character {
      'd' => r"\p{Nd}".into(),
      'D' => r"\P{Nd}".into(),
      's' => r"\p{White_Space}".into(),
      'S' => r"\P{White_Space}".into(),
      'w' if in_class => WORD.into(),
      'w' => format!("[{WORD}]"),
      'W' => format!("[^{WORD}]"),
      _ => return None,
    };

    Some(class)
  }

  fn reference(&self, name: &str) -> String {
    match self.context.rule(name) {
      Some(rule) if rule.hidden() => format!("_{name}"),
      _ => name.into(),
    }
  }

  fn regex(contents: &str) -> Option<String> {
    let regex = PortableRegex::new(contents)?;

    let flags = if regex.insensitive { "i" } else { "" };

    Some(format!(
      "/{}/{flags}",
      PortableRegex::translate(regex.contents, Self::perl_class)
    ))
  }

  fn tables(
    grammar: &Grammar,
    language: &Language,
  ) -> CompileResult<Option<Vec<DfaTable>>> {
    if let Some(mode) = grammar.modes.first() {
      return language.tables().map(Some).ok_or_else(|| {
        vec![Backend::TreeSitter.unsupported(
          "lexer modes whose tokens do not compile to a DFA",
          mode.name.range(),
        )]
      });
    }

    if !grammar.layouts.is_empty()
      && let Some(tables) = language.tables()
    {
      return Ok(Some(tables));
    }

    Backend::TreeSitter.check_tokens(&grammar.tokens, |token| {
      Self::regex(token.regex.contents())
        .is_none()
        .then_some(PortableRegex::UNSUPPORTED)
    })?;

    let Some(tables) = language.tables() else {
      return Ok(None);
    };

    let words = Self::words(grammar, language);

    let contextual =
      tables
        .iter()
        .flat_map(DfaTable::extensions)
        .any(|(shorter, longer)| {
          let skipped = language.trivia(longer);

          let operators = language.literal(shorter) && language.literal(longer);

          let keywords = words.contains(&shorter) && words.contains(&longer);

          !(skipped || operators || keywords)
        });

    Ok(contextual.then_some(tables))
  }

  fn words(grammar: &Grammar, language: &Language) -> BTreeSet<SyntaxKind> {
    let keywords =
      |token: &TokenDeclaration| {
        let Some(word) = language.kind(token.name.text) else {
          return BTreeSet::new();
        };

        let Some(regex) = language
          .patterns
          .iter()
          .find_map(|(kind, pattern)| (*kind == word).then_some(pattern))
        else {
          return BTreeSet::new();
        };

        let literals = language.patterns.iter().filter_map(
          |(kind, pattern)| match pattern {
            Pattern::Literal(text)
              if Pattern::word(text)
                && regex.match_length(text) == Some(text.len()) =>
            {
              Some(*kind)
            }
            _ => None,
          },
        );

        literals
          .chain(language.regex_keywords(token))
          .collect::<BTreeSet<SyntaxKind>>()
      };

    let contextual = grammar
      .tokens
      .iter()
      .find(|token| token.annotations.has(AnnotationKind::Contextual));

    let Some((token, mut words)) = contextual
      .map(|token| (token, keywords(token)))
      .or_else(|| {
        grammar.tokens.iter().find_map(|token| {
          let words = keywords(token);
          (!words.is_empty()).then_some((token, words))
        })
      })
    else {
      return BTreeSet::new();
    };

    words.extend(language.kind(token.name.text));

    words
  }

  fn write_conflicts(&self, f: &mut Formatter) -> fmt::Result {
    let conflicts = self.conflicts();

    if conflicts.is_empty() {
      return Ok(());
    }

    writeln!(f)?;
    writeln!(f, "  conflicts: $ => [")?;

    for conflict in conflicts {
      writeln!(f, "    [$.{conflict}],")?;
    }

    writeln!(f, "  ],")
  }

  fn write_entry(&self, f: &mut Formatter) -> fmt::Result {
    let Some(entry) = self.context.grammar().entry() else {
      return Ok(());
    };

    let reference = self.reference(entry.name.text);

    if self.context.nullable().contains(entry.name.text) {
      writeln!(f, "    source_file: $ => optional($.{reference}),")
    } else {
      writeln!(f, "    source_file: $ => $.{reference},")
    }
  }

  fn write_externals(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    if !self.scanned && !self.eof && grammar.layouts.is_empty() {
      return Ok(());
    }

    writeln!(f)?;
    writeln!(f, "  externals: $ => [")?;

    if self.scanned {
      for (kind, pattern) in &self.language.patterns {
        match pattern {
          Pattern::Literal(text) => writeln!(f, "    {},", quote(text, '\''))?,
          Pattern::Regex(_) => {
            writeln!(f, "    $.{},", self.language.name(*kind))?;
          }
        }
      }

      for (index, (kind, _)) in self.language.patterns.iter().enumerate() {
        if self.language.immediate(*kind).is_some() {
          writeln!(f, "    $._immediate_{index},")?;
        }
      }
    }

    for layout in Layout::VARIANTS {
      if let Some(declaration) = grammar
        .layouts
        .iter()
        .find(|declaration| declaration.layout == *layout)
      {
        writeln!(f, "    $.{},", declaration.name.text)?;
      }
    }

    if !grammar.layouts.is_empty() {
      writeln!(f, "    $._error_sentinel,")?;
    }

    if self.eof {
      writeln!(f, "    $._eof,")?;
    }

    writeln!(f, "  ],")
  }

  fn write_extras(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(f)?;
    writeln!(f, "  extras: $ => [")?;

    for token in &self.context.grammar().tokens {
      if token.trivia {
        writeln!(f, "    $.{},", token.name.text)?;
      }
    }

    writeln!(f, "  ],")
  }

  fn write_labels(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    let mut names = Vec::new();

    for rule in &grammar.rules {
      for label in rule.labels() {
        let name = self.label(rule, label);

        if !names.contains(&name) {
          names.push(name);
        }
      }
    }

    for name in names {
      let choices = grammar
        .rules
        .iter()
        .flat_map(|rule| {
          rule
            .alternatives
            .iter()
            .map(move |alternative| (rule, alternative))
        })
        .filter(|(rule, alternative)| {
          alternative
            .label
            .is_some_and(|label| self.label(rule, label.text) == name)
        })
        .filter_map(|(_, alternative)| self.alternative(alternative))
        .collect();

      Self::write_rule(f, &name, choices)?;
    }

    Ok(())
  }

  fn write_rule(
    f: &mut Formatter,
    name: &str,
    choices: Vec<String>,
  ) -> fmt::Result {
    let body = Self::call("choice", choices);

    writeln!(f)?;

    if body.starts_with('\'') {
      writeln!(f, "    {name}: $ => prec(0, {body}),")
    } else {
      writeln!(f, "    {name}: $ => {body},")
    }
  }

  fn write_rules(&self, f: &mut Formatter) -> fmt::Result {
    for rule in &self.context.grammar().rules {
      let mut choices = Vec::new();

      for alternative in &rule.alternatives {
        match alternative.label {
          Some(label) => {
            let name = self.label(rule, label.text);

            let choice = if name == label.text {
              format!("$.{name}")
            } else {
              format!("alias($.{name}, $.{})", label.text)
            };

            if !choices.contains(&choice) {
              choices.push(choice);
            }
          }
          None => choices.extend(self.alternative(alternative)),
        }
      }

      Self::write_rule(f, &self.reference(rule.name.text), choices)?;
    }

    Ok(())
  }

  fn write_tokens(&self, f: &mut Formatter) -> fmt::Result {
    for token in &self.context.grammar().tokens {
      let regex = Self::regex(token.regex.contents()).ok_or(fmt::Error)?;

      writeln!(f)?;
      writeln!(f, "    {}: $ => {regex},", token.name.text)?;
    }

    Ok(())
  }

  fn write_word(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    if let Some(word) = grammar
      .tokens
      .iter()
      .find(|token| token.annotations.has(AnnotationKind::Contextual))
    {
      writeln!(f)?;
      return writeln!(f, "  word: $ => $.{},", word.name.text);
    }

    let Some((word, keywords)) = grammar.tokens.iter().find_map(|token| {
      let keywords = self
        .language
        .keywords(token)
        .into_iter()
        .filter(|keyword| Pattern::word(keyword))
        .map(|keyword| quote(keyword, '\''))
        .chain(
          self
            .language
            .regex_keywords(token)
            .into_iter()
            .map(|kind| format!("$.{}", self.language.name(kind))),
        )
        .collect::<Vec<String>>();
      (!keywords.is_empty()).then_some((token, keywords))
    }) else {
      return Ok(());
    };

    writeln!(f)?;
    writeln!(f, "  word: $ => $.{},", word.name.text)?;
    writeln!(f)?;
    writeln!(f, "  reserved: {{")?;
    writeln!(f, "    global: $ => [")?;

    for keyword in keywords {
      writeln!(f, "      {keyword},")?;
    }

    writeln!(f, "    ],")?;
    writeln!(f, "  }},")
  }
}

impl Display for TreeSitterGrammar<'_, '_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let grammar = self.context.grammar();

    writeln!(f, "module.exports = grammar({{")?;

    writeln!(f, "  name: '{}',", grammar.name.text)?;

    self.write_extras(f)?;
    self.write_conflicts(f)?;
    self.write_externals(f)?;

    if !self.scanned {
      self.write_word(f)?;
    }

    writeln!(f)?;
    writeln!(f, "  rules: {{")?;

    self.write_entry(f)?;
    self.write_rules(f)?;
    self.write_labels(f)?;

    if !self.scanned {
      self.write_tokens(f)?;
    }

    writeln!(f, "  }},")?;
    writeln!(f, "}});")
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn injections() {
    let artifacts = Backend::TreeSitter
      .generate(
        "grammar foo; token bar = /baz/ @inject(qux); Quux = bar;",
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts
        .iter()
        .map(|artifact| artifact.path.to_str().unwrap())
        .collect::<Vec<&str>>(),
      [
        "grammar.js",
        "queries/highlights.scm",
        "queries/locals.scm",
        "queries/folds.scm",
        "queries/tags.scm",
        "tree-sitter.json",
        "queries/injections.scm",
      ],
    );

    assert_eq!(
      serde_json::from_str::<Value>(&artifacts[5].contents).unwrap(),
      json!({
        "$schema": "https://tree-sitter.github.io/tree-sitter/assets/schemas/config.schema.json",
        "grammars": [
          {
            "name": "foo",
            "scope": "source.foo",
            "file-types": ["foo"],
            "injection-regex": "^foo$",
            "highlights": "queries/highlights.scm",
            "locals": "queries/locals.scm",
            "tags": "queries/tags.scm",
            "injections": "queries/injections.scm",
          },
        ],
        "metadata": {
          "version": "0.1.0",
        },
      }),
    );

    assert_eq!(
      artifacts[6].contents,
      indoc! {r#"
        ((bar) @injection.content
          (#set! injection.language "qux"))
      "#},
    );
  }

  #[test]
  fn mode_injections() {
    let artifacts = Backend::TreeSitter
      .generate(
        "grammar foo; mode bar @inject(baz); token qux = /a/ @push(bar); token quux = /b/ @mode(bar) @pop; token corge = /c/ @mode(bar); Grault = qux corge quux;",
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts
        .iter()
        .find(|artifact| artifact.path.ends_with("queries/injections.scm"))
        .unwrap()
        .contents,
      indoc! {r#"
        ((corge) @injection.content
          (#set! injection.language "baz"))
      "#},
    );
  }

  #[test]
  fn regex() {
    #[track_caller]
    fn case(contents: &str, expected: Option<&str>) {
      assert_eq!(
        TreeSitterGrammar::regex(contents),
        expected.map(str::to_string)
      );
    }

    case("(?i)foo", Some("/foo/i"));
    case("(?:foo)", Some("/(?:foo)/"));
    case("(?<foo>bar)", Some("/(?<foo>bar)/"));
    case(r"\(?foo", Some(r"/\(?foo/"));
    case("[(?]", Some("/[(?]/"));
    case("foo(?i)bar", None);
    case("(?P<foo>bar)", None);
    case(
      r"\s\S\d\D\\s",
      Some(r"/\p{White_Space}\P{White_Space}\p{Nd}\P{Nd}\\s/"),
    );
    case(
      r"\w\W[\w-]",
      Some(concat!(
        r"/[\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\p{Join_Control}]",
        r"[^\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\p{Join_Control}]",
        r"[\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\p{Join_Control}-]/",
      )),
    );
    case(
      r"[\W-]",
      Some(r"/[[^\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\p{Join_Control}]-]/"),
    );
  }

  #[test]
  fn tables() {
    #[track_caller]
    fn case(source: &str, expected: bool) {
      let grammar = Parser::parse(source).unwrap();

      let context = Context::new(&grammar);

      assert_eq!(
        TreeSitterGrammar::tables(&grammar, &Language::new(&context).unwrap())
          .unwrap()
          .is_some(),
        expected,
      );
    }

    case("grammar foo; token bar = /[a-z]+/; Baz = 'qux' bar;", false);
    case(
      "grammar foo; token bar = /[a-z]+/ @contextual; Baz = 'qux' bar;",
      false,
    );
    case("grammar foo; Bar = '=' '==';", false);
    case(
      "grammar foo; token bar = /#/; trivia baz = /#[a-z]+/; Qux = bar;",
      false,
    );
    case(
      "grammar foo; token bar = /[0-9]+/; token baz = /[0-9a-z]+/; Qux = bar baz;",
      true,
    );
  }

  #[test]
  fn shared_labels() {
    let artifacts = Backend::TreeSitter
      .generate(
        "grammar foo; Bar = Baz: 'baz' | Qux; Qux = Baz: 'qux';",
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts[0].contents,
      indoc! {"
        module.exports = grammar({
          name: 'foo',

          extras: $ => [
          ],

          rules: {
            source_file: $ => $.Bar,

            Bar: $ => choice(alias($._Baz_Bar, $.Baz), $._Qux),

            _Qux: $ => alias($._Baz_Qux, $.Baz),

            _Baz_Bar: $ => prec(0, 'baz'),

            _Baz_Qux: $ => prec(0, 'qux'),
          },
        });
      "},
    );
  }

  #[test]
  fn contextual() {
    let artifacts = Backend::TreeSitter
      .generate(
        "grammar foo; token bar = /[a-z]+/ @contextual; Baz = 'qux' | bar;",
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts[0].contents,
      indoc! {"
        module.exports = grammar({
          name: 'foo',

          extras: $ => [
          ],

          word: $ => $.bar,

          rules: {
            source_file: $ => $.Baz,

            Baz: $ => choice('qux', choice($.bar, prec(-1, alias('qux', $.bar)))),

            bar: $ => /[a-z]+/,
          },
        });
      "},
    );
  }

  #[test]
  fn eof() {
    let artifacts = Backend::TreeSitter
      .generate(
        "grammar foo; token bar = /[a-z]+/; Baz = bar (';' | eof);",
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts[0].contents,
      indoc! {"
        module.exports = grammar({
          name: 'foo',

          extras: $ => [
          ],

          externals: $ => [
            $._eof,
          ],

          rules: {
            source_file: $ => $.Baz,

            Baz: $ => prec.right(seq($.bar, choice(';', $._eof))),

            bar: $ => /[a-z]+/,
          },
        });
      "},
    );
  }

  #[test]
  fn immediate() {
    let artifacts = Backend::TreeSitter
      .generate("grammar foo; token bar = /baz/; Qux = 'quux' @immediate bar @immediate;", None)
      .unwrap();

    assert_eq!(
      artifacts[0].contents,
      indoc! {"
        module.exports = grammar({
          name: 'foo',

          extras: $ => [
          ],

          rules: {
            source_file: $ => $.Qux,

            Qux: $ => seq(token.immediate('quux'), alias(token.immediate(/baz/), $.bar)),

            bar: $ => /baz/,
          },
        });
      "},
    );
  }

  #[test]
  fn layouts_and_modes() {
    let artifacts = Backend::TreeSitter
      .generate("grammar foo; mode bar; layout baz: newline; token qux = /a/ @push(bar); token quux = /b/ @mode(bar) @pop; Corge = qux quux baz;", None)
      .unwrap();

    assert_eq!(
      artifacts[0].contents,
      indoc! {"
        module.exports = grammar({
          name: 'foo',

          extras: $ => [
          ],

          externals: $ => [
            $.qux,
            $.quux,
            $.baz,
            $._error_sentinel,
          ],

          rules: {
            source_file: $ => $.Corge,

            Corge: $ => seq($.qux, $.quux, $.baz),
          },
        });
      "},
    );
  }

  #[test]
  fn immediate_with_modes() {
    let artifacts = Backend::TreeSitter
      .generate(
        "grammar foo; mode bar; token baz = /qux/; Quux = baz @immediate;",
        None,
      )
      .unwrap();

    assert_eq!(
      artifacts[0].contents,
      indoc! {"
        module.exports = grammar({
          name: 'foo',

          extras: $ => [
          ],

          externals: $ => [
            $.baz,
            $._immediate_0,
          ],

          rules: {
            source_file: $ => $.Quux,

            Quux: $ => alias($._immediate_0, $.baz),
          },
        });
      "},
    );
  }
}
