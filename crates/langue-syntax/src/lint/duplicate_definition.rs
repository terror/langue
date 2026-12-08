use super::*;

fn duplicates(names: &[Token]) -> Vec<Diagnostic> {
  let mut first = HashMap::<&str, Token>::new();

  let mut diagnostics = Vec::new();

  for name in names {
    match first.get(name.text).copied() {
      Some(original) => diagnostics.push(
        Diagnostic::new(
          format!("duplicate definition of `{}`", name.text),
          name.range(),
        )
        .label("first defined here", original.range()),
      ),
      None => {
        first.insert(name.text, *name);
      }
    }
  }

  diagnostics
}

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let mut diagnostics = duplicates(
    &context
      .grammar()
      .kinds
      .iter()
      .map(|kind| kind.name)
      .collect::<Vec<Token>>(),
  );
  diagnostics.extend(duplicates(
    &context
      .grammar()
      .modes
      .iter()
      .map(|mode| mode.name)
      .collect::<Vec<Token>>(),
  ));
  diagnostics.extend(duplicates(&symbols(context)));
  diagnostics
}

fn symbols<'src>(context: &Context<'_, 'src>) -> Vec<Token<'src>> {
  let mut labels = HashSet::new();

  let mut symbols = context.symbols().to_vec();

  symbols.extend(
    context
      .grammar()
      .rules
      .iter()
      .flat_map(|rule| &rule.alternatives)
      .filter_map(|alternative| alternative.label)
      .filter(|label| labels.insert(label.text)),
  );

  symbols.sort_by_key(|symbol| symbol.offset);

  symbols
}
