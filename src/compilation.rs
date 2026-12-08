use super::*;

pub(crate) type CompileResult<T> = Result<T, Vec<Diagnostic>>;

pub(crate) struct Compilation<'a, 'src> {
  pub(crate) context: &'a Context<'a, 'src>,
  pub(crate) language: &'a Language,
  pub(crate) source: &'src str,
}

impl Compilation<'_, '_> {
  pub(crate) fn name(&self) -> &str {
    self.context.grammar().name.map_or("", |name| name.text)
  }

  pub(crate) fn run<T>(
    source: &str,
    f: impl FnOnce(&Compilation) -> CompileResult<T>,
  ) -> CompileResult<T> {
    let grammar = Parser::parse(source)?;

    let context = Context::new(&grammar);

    let language = Language::new(&context)?;

    f(&Compilation {
      context: &context,
      language: &language,
      source,
    })
  }
}
