use super::*;

#[derive(Clone, Copy, Debug, Display, EnumString, PartialEq)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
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
  pub(crate) fn check_modes(self, grammar: &Grammar) -> CompileResult<()> {
    let Some(mode) = grammar.modes.first() else {
      return Ok(());
    };

    Err(vec![
      self.unsupported("grammars with lexer modes", mode.range()),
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
  ) -> Result<Vec<Artifact>, Vec<Diagnostic>> {
    Compilation::run(source, |compilation| match self {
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

  fn unsupported(self, feature: &str, range: Range<usize>) -> Diagnostic {
    Diagnostic::new(
      format!("cannot export {feature} to {}", self.display_name()),
      range,
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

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
        backend.generate(source),
        Err(vec![Diagnostic::new(message, range)]),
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
      Backend::Rust,
      "grammar foo; Bar = Baz: 'baz' | 'qux';",
      "cannot generate `Bar`: rule mixes labeled and unlabeled alternatives",
      13..16,
    );
  }
}
