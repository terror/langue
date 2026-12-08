use super::*;

pub(crate) struct Compiled {
  pub(crate) diagnostics: Vec<Diagnostic>,
  pub(crate) language: Option<Language>,
  pub(crate) name: Option<String>,
}

impl Compiled {
  pub(crate) fn new(source: &str) -> Self {
    let (diagnostics, language) = check_and_compile(source);

    Self {
      diagnostics,
      language,
      name: Parser::parse(source)
        .ok()
        .map(|grammar| grammar.name.text.to_owned()),
    }
  }
}
