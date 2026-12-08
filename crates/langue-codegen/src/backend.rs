use {
  self::{
    gbnf_compiler::GbnfCompiler, gbnf_conflict::GbnfConflict,
    gbnf_dfa::GbnfDfa, gbnf_grammar::GbnfGrammar, gbnf_node::GbnfNode,
    gbnf_parts::GbnfParts, gbnf_summary::GbnfSummary,
    gbnf_terminal::GbnfTerminal, lark_expression::LarkExpression,
    lark_grammar::LarkGrammar, lark_pattern::LarkPattern,
    portable_regex::PortableRegex, rust_accessor::RustAccessor,
    rust_accessors::RustAccessors, rust_child::RustChild,
    rust_constructor::RustConstructor, rust_declaration::RustDeclaration,
    rust_kind_pattern::RustKindPattern, rust_parameter::RustParameter,
    rust_part::RustPart, rust_position::RustPosition, rust_syntax::RustSyntax,
    tree_sitter_captures::TreeSitterCaptures,
    tree_sitter_config::TreeSitterConfig,
    tree_sitter_injections::TreeSitterInjections,
    tree_sitter_occurrence::TreeSitterOccurrence,
    tree_sitter_pattern::TreeSitterPattern,
    tree_sitter_scanner::TreeSitterScanner, tree_sitter_tags::TreeSitterTags,
  },
  super::*,
};

pub(crate) use self::{
  language_configuration::LanguageConfiguration,
  textmate_grammar::TextmateGrammar, tree_sitter_folds::TreeSitterFolds,
  tree_sitter_grammar::TreeSitterGrammar,
  tree_sitter_highlights::TreeSitterHighlights,
  tree_sitter_locals::TreeSitterLocals,
};

mod gbnf_compiler;
mod gbnf_conflict;
mod gbnf_dfa;
mod gbnf_grammar;
mod gbnf_node;
mod gbnf_parts;
mod gbnf_summary;
mod gbnf_terminal;
mod language_configuration;
mod lark_expression;
mod lark_grammar;
mod lark_pattern;
mod portable_regex;
mod rust_accessor;
mod rust_accessors;
mod rust_child;
mod rust_constructor;
mod rust_declaration;
mod rust_kind_pattern;
mod rust_parameter;
mod rust_part;
mod rust_position;
mod rust_syntax;
mod textmate_grammar;
mod tree_sitter_captures;
mod tree_sitter_config;
mod tree_sitter_folds;
mod tree_sitter_grammar;
mod tree_sitter_highlights;
mod tree_sitter_injections;
mod tree_sitter_locals;
mod tree_sitter_occurrence;
mod tree_sitter_pattern;
mod tree_sitter_scanner;
mod tree_sitter_tags;

#[derive(Clone, Copy, Debug, Display, EnumIter, EnumString, PartialEq)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[strum(serialize_all = "kebab-case")]
pub enum Backend {
  Gbnf,
  LanguageConfiguration,
  Lark,
  Rust,
  Textmate,
  TreeSitter,
}

impl Backend {
  fn adjacent(grammar: &Grammar) -> HashSet<usize> {
    let mut adjacent = HashSet::new();

    for rule in &grammar.rules {
      for alternative in &rule.alternatives {
        alternative.expression.walk(&mut |expression| {
          let Expression::Sequence(elements) = expression else {
            return;
          };

          for pair in elements.windows(2) {
            let Expression::Annotated { annotations, .. } = &pair[1] else {
              continue;
            };

            let immediate = annotations.iter().find(|annotation| {
              annotation.kind() == Some(AnnotationKind::Immediate)
            });

            if let Some(annotation) = immediate
              && pair[1].immediate().is_some()
              && Self::terminal(grammar, &pair[0])
            {
              adjacent.insert(annotation.name.range().start);
            }
          }
        });
      }
    }

    adjacent
  }

  #[must_use]
  pub fn approximations(self, source: &str) -> Vec<Diagnostic> {
    let Ok(grammar) = Parser::parse(source) else {
      return Vec::new();
    };

    match self {
      Self::Gbnf | Self::Lark => self.immediates(source, &grammar),
      Self::TreeSitter => {
        let context = Context::new(&grammar);

        let Ok(language) = Language::new(&context) else {
          return Vec::new();
        };

        TreeSitterInjections {
          grammar: &grammar,
          language: &language,
        }
        .unsupported()
      }
      Self::LanguageConfiguration | Self::Rust | Self::Textmate => Vec::new(),
    }
  }

  pub(crate) fn check_layouts(self, grammar: &Grammar) -> CompileResult<()> {
    let Some(layout) = grammar.layouts.first() else {
      return Ok(());
    };

    Err(vec![self.unsupported("layout tokens", layout.name.range())])
  }

  pub(crate) fn check_modes(self, grammar: &Grammar) -> CompileResult<()> {
    let Some(mode) = grammar.modes.first() else {
      return Ok(());
    };

    Err(vec![
      self.unsupported("grammars with lexer modes", mode.name.range()),
    ])
  }

  pub(crate) fn check_tokens<'a, 'src: 'a>(
    self,
    tokens: impl IntoIterator<Item = &'a TokenDeclaration<'src>>,
    feature: impl Fn(&TokenDeclaration<'src>) -> Option<&'static str>,
  ) -> CompileResult<()> {
    let diagnostics = tokens
      .into_iter()
      .filter_map(|token| {
        Some(self.unsupported(feature(token)?, token.regex.range()))
      })
      .collect::<Vec<Diagnostic>>();

    if diagnostics.is_empty() {
      Ok(())
    } else {
      Err(diagnostics)
    }
  }

  fn display_name(self) -> &'static str {
    match self {
      Self::Gbnf => "GBNF",
      Self::LanguageConfiguration => "a language configuration",
      Self::Lark => "Lark",
      Self::Rust => "Rust",
      Self::Textmate => "TextMate",
      Self::TreeSitter => "Tree-sitter",
    }
  }

  pub fn generate(
    self,
    source: &str,
    messages: Option<&str>,
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    Compilation::run(source, messages, &[], |compilation| match self {
      Self::Gbnf => GbnfGrammar::artifacts(compilation),
      Self::LanguageConfiguration => {
        Ok(LanguageConfiguration::artifacts(compilation))
      }
      Self::Lark => LarkGrammar::artifacts(compilation),
      Self::Rust => RustSyntax::artifacts(compilation),
      Self::Textmate => TextmateGrammar::artifacts(compilation),
      Self::TreeSitter => TreeSitterGrammar::artifacts(compilation),
    })
  }

  fn immediates(self, source: &str, grammar: &Grammar) -> Vec<Diagnostic> {
    let language = source
      .parse::<Language>()
      .ok()
      .filter(|_| self == Self::Lark);

    let adjacent = Self::adjacent(grammar);

    let mut approximated = None;

    for rule in &grammar.rules {
      for alternative in &rule.alternatives {
        alternative.expression.walk(&mut |expression| {
          let Expression::Annotated { annotations, .. } = expression else {
            return;
          };

          let Some(annotation) = annotations.iter().find(|annotation| {
            annotation.kind() == Some(AnnotationKind::Immediate)
          }) else {
            return;
          };

          let exact = match self {
            Self::Gbnf => adjacent.contains(&annotation.name.range().start),
            _ => language.as_ref().zip(expression.immediate()).is_some_and(
              |(language, token)| {
                LarkGrammar::behind(language, token).is_some()
              },
            ),
          };

          if !exact {
            approximated.get_or_insert(annotation.name.range());
          }
        });
      }
    }

    approximated
      .map(|range| {
        Diagnostic::warning(
          format!(
            "exporting immediate tokens to {} as tokens that may follow trivia",
            self.display_name()
          ),
          range,
        )
        .code("export")
      })
      .into_iter()
      .collect()
  }

  fn terminal(grammar: &Grammar, expression: &Expression) -> bool {
    match expression {
      Expression::Annotated { expression, .. }
      | Expression::Field { expression, .. } => {
        Self::terminal(grammar, expression)
      }
      Expression::Literal(_) => true,
      Expression::Name(name) => {
        grammar.rules.iter().all(|rule| rule.name.text != name.text)
      }
      _ => false,
    }
  }

  fn unsupported(self, feature: &str, range: Range<usize>) -> Diagnostic {
    Diagnostic::new(
      format!("cannot export {feature} to {}", self.display_name()),
      range,
    )
    .code("export")
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*, langue_syntax::check, pretty_assertions::assert_eq, std::thread,
  };

  #[test]
  fn approximations() {
    #[track_caller]
    fn case(backend: Backend, source: &str, expected: &[Diagnostic]) {
      assert_eq!(backend.approximations(source), expected);
    }

    let source = "grammar foo; trivia bar = / +/; token baz = /a /; Qux = baz Quux; Quux = 'qux' @immediate;";

    for backend in [Backend::Gbnf, Backend::Lark] {
      case(
        backend,
        source,
        &[Diagnostic::warning(
          format!(
            "exporting immediate tokens to {} as tokens that may follow trivia",
            backend.display_name(),
          ),
          80..89,
        )
        .code("export")],
      );
    }

    case(Backend::TreeSitter, source, &[]);
    case(
      Backend::Gbnf,
      "grammar foo; Bar = 'baz' 'qux' @immediate;",
      &[],
    );
    case(Backend::Lark, "grammar foo; Bar = 'baz';", &[]);
    case(
      Backend::Lark,
      "grammar foo; trivia bar = / +/; Baz = 'qux' 'quux' @immediate;",
      &[],
    );

    case(
      Backend::TreeSitter,
      "grammar foo; mode bar @inject(baz); token qux = /a/ @mode(bar); token quux = /b/ @mode(bar); Corge = qux quux;",
      &[Diagnostic::warning(
        "exporting mode `bar` to Tree-sitter without injecting `baz`, since Tree-sitter can only inject a mode that matches a single token",
        18..21,
      )
      .code("export")],
    );
  }

  #[test]
  fn depth() {
    let grammar = format!(
      "grammar foo; Bar = {}'quux'{};",
      "('foo' bar:".repeat(64),
      "* @greedy 'baz' | 'qux')".repeat(64),
    );

    thread::Builder::new()
      .stack_size(1 << 20)
      .spawn(move || {
        assert_eq!(check(&grammar), Vec::new());

        for backend in [Backend::Lark, Backend::Rust, Backend::TreeSitter] {
          assert_eq!(backend.generate(&grammar, None).err(), None);
        }
      })
      .unwrap()
      .join()
      .unwrap();
  }

  #[test]
  fn errors() {
    #[track_caller]
    fn case(
      backend: Backend,
      source: &str,
      message: &str,
      range: Range<usize>,
    ) {
      assert_eq!(
        backend.generate(source, None),
        Err(vec![Diagnostic::new(message, range).code("export")]),
      );
    }

    case(
      Backend::Gbnf,
      "grammar foo; token bar = /baz*?/; Qux = bar;",
      "cannot export lazy repetitions to GBNF",
      25..32,
    );

    case(
      Backend::Gbnf,
      "grammar foo; token bar = /baz/; Qux = 'baz' bar;",
      "cannot export tokens that only match keywords to GBNF",
      25..30,
    );

    case(
      Backend::Lark,
      "grammar foo; layout bar: newline; Baz = bar;",
      "cannot export layout tokens to Lark",
      20..23,
    );

    case(
      Backend::Lark,
      "grammar foo; mode bar; token baz = /qux/; Quux = baz;",
      "cannot export grammars with lexer modes to Lark",
      18..21,
    );

    case(
      Backend::Textmate,
      "grammar foo; token bar = /(?s)baz/ @highlight(string); Qux = bar;",
      "cannot export inline regex flags or `(?P<name>...)` groups to TextMate",
      25..34,
    );

    case(
      Backend::Textmate,
      "grammar foo; token bar = /baz|bazqux/ @highlight(string); Quux = bar;",
      "cannot export regexes whose first match is shorter than their longest match to TextMate",
      25..37,
    );

    case(
      Backend::Lark,
      "grammar foo; token bar = /baz|bazqux/; Quux = bar;",
      "cannot export regexes whose first match is shorter than their longest match to Lark",
      25..37,
    );

    case(
      Backend::TreeSitter,
      "grammar foo; token bar = /(?s)baz/; Qux = bar;",
      "cannot export inline regex flags or `(?P<name>...)` groups to Tree-sitter",
      25..34,
    );

    case(
      Backend::TreeSitter,
      r"grammar foo; mode bar; token baz = /\bqux/; Quux = baz;",
      "cannot export lexer modes whose tokens do not compile to a DFA to Tree-sitter",
      18..21,
    );

    case(
      Backend::Rust,
      "grammar foo; Bar = Baz: 'baz' | 'qux';",
      "cannot generate `Bar`: rule mixes labeled and unlabeled alternatives",
      13..16,
    );
  }
}
