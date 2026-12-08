use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  context
    .grammar()
    .imports
    .iter()
    .map(|import| {
      Diagnostic::new(
        format!("unresolved import {}", import.path.text),
        import.path.range(),
      )
      .help("imports are resolved when a grammar is loaded from a file, such as by the `langue` command")
    })
    .collect()
}
