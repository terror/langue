use super::*;

pub(super) fn run(context: &Context) -> Vec<Diagnostic> {
  let layouts = &context.grammar().layouts;

  let declared = |layout: Layout| {
    layouts
      .iter()
      .any(|declaration| declaration.layout == layout)
  };

  layouts
    .iter()
    .filter_map(|declaration| {
      let missing = match declaration.layout {
        Layout::Dedent => Layout::Indent,
        Layout::Indent => Layout::Dedent,
        Layout::Newline => return None,
      };

      (!declared(missing)).then(|| {
        Diagnostic::new(
          format!(
            "`{}` layout token without a `{missing}` layout token",
            declaration.layout
          ),
          declaration.name.range(),
        )
        .help(format!(
          "declare one, such as `layout {missing}: {missing};`"
        ))
      })
    })
    .collect()
}
