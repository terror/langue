use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  context
    .symbols()
    .iter()
    .filter(|symbol| symbol.text == EOF)
    .chain(
      context
        .grammar()
        .modes
        .iter()
        .map(|mode| &mode.name)
        .filter(|mode| mode.text == DEFAULT_MODE),
    )
    .map(|symbol| {
      Diagnostic::new(
        format!("`{}` is a reserved name", symbol.text),
        symbol.range(),
      )
    })
    .collect()
}
