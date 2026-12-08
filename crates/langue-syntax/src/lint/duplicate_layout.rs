use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let mut first = HashMap::<Layout, Token>::new();

  let mut diagnostics = Vec::new();

  for declaration in &context.grammar().layouts {
    match first.get(&declaration.layout) {
      Some(original) => diagnostics.push(
        Diagnostic::new(
          format!("duplicate `{}` layout token", declaration.layout),
          declaration.name.range(),
        )
        .label("first declared here", original.range()),
      ),
      None => {
        first.insert(declaration.layout, declaration.name);
      }
    }
  }

  diagnostics
}
