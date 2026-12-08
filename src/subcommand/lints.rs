use super::*;

pub(crate) fn run() -> Result {
  let width = Lint::iter()
    .map(|lint| lint.code().len())
    .max()
    .unwrap_or_default();

  print(
    Lint::iter()
      .map(|lint| format!("{:width$} {}\n", lint.code(), lint.severity()))
      .collect::<Vec<String>>()
      .concat(),
  )
}
