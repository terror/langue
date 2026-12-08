use super::*;

#[must_use]
pub fn check(source: &str) -> Vec<Diagnostic> {
  match Parser::parse(source) {
    Ok(grammar) => Analyzer::analyze(&Context::new(&grammar)),
    Err(diagnostics) => diagnostics,
  }
}

#[must_use]
pub fn check_and_compile(source: &str) -> (Vec<Diagnostic>, Option<Language>) {
  let grammar = match Parser::parse(source) {
    Ok(grammar) => grammar,
    Err(diagnostics) => return (diagnostics, None),
  };

  let context = Context::new(&grammar);

  let diagnostics = Analyzer::analyze(&context);

  if diagnostics.iter().any(Diagnostic::is_error) {
    return (diagnostics, None);
  }

  let language = Compiler::compile(&context).ok();

  (diagnostics, language)
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn check_and_compile() {
    #[track_caller]
    fn case(source: &str, diagnostics: &[Diagnostic], compiled: bool) {
      let (actual, language) = super::check_and_compile(source);
      assert_eq!(actual, diagnostics);
      assert_eq!(language.is_some(), compiled);
    }

    case(
      "grammar",
      &[
        Diagnostic::new("expected identifier, found end of file", 7..7)
          .code("syntax"),
      ],
      false,
    );
    case(
      "grammar foo; Bar = baz;",
      &[Diagnostic {
        code: Some("undefined_name"),
        ..Diagnostic::new("undefined rule or token `baz`", 19..22).help(
          "define a rule, such as `baz = 'foo';`, or a token, such as `token baz = /foo/;`",
        )
      }],
      false,
    );
    case(
      "grammar foo; Bar = 'baz'; Qux = 'bob';",
      &[Diagnostic {
        code: Some("unused_rule"),
        severity: Severity::Warning,
        ..Diagnostic::new("unused rule `Qux`", 26..29)
      }],
      true,
    );
  }

  #[test]
  fn examples() {
    #[track_caller]
    fn case(source: &str) {
      assert_eq!(check(source), Vec::new());
    }

    case(include_str!("../../../examples/graphql.langue"));
    case(include_str!("../../../examples/ini.langue"));
    case(include_str!("../../../examples/json.langue"));
    case(include_str!("../../../examples/just.langue"));
    case(include_str!("../../../examples/langue.langue"));
    case(include_str!("../../../examples/lua.langue"));
    case(include_str!("../../../examples/modules.langue"));
    case(include_str!("../../../examples/sql.langue"));
    case(include_str!("../../../examples/struk.langue"));
    case(include_str!("../../../examples/toml.langue"));
  }
}
