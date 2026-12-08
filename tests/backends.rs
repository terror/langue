use super::*;

fn render(text: &str, diagnostics: &[Diagnostic]) -> String {
  diagnostics
    .iter()
    .map(|diagnostic| {
      let prefix = &text[..diagnostic.range.start];

      let line = prefix.matches('\n').count() + 1;

      let column = prefix
        .rfind('\n')
        .map_or(prefix, |newline| &prefix[newline + 1..])
        .chars()
        .count()
        + 1;

      let severity = match diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
      };

      format!("{line}:{column}: {severity}: {}\n", diagnostic.message)
    })
    .collect::<Vec<String>>()
    .concat()
}

#[test]
fn backends() {
  for example in EXAMPLES {
    for backend in Backend::iter().filter(|backend| *backend != Backend::Rust) {
      let snapshots = match backend.generate(example.grammar(), None) {
        Ok(artifacts) => artifacts
          .into_iter()
          .map(|artifact| {
            (artifact.path.display().to_string(), artifact.contents)
          })
          .collect::<Vec<(String, String)>>(),
        Err(diagnostics) => {
          vec![("errors".into(), render(example.grammar(), &diagnostics))]
        }
      };

      insta::with_settings!(
        {
          omit_expression => true,
          prepend_module_to_snapshot => false,
          snapshot_path => format!("backends/{backend}/{}", example.name),
        },
        {
          for (name, contents) in snapshots {
            assert_snapshot!(name, contents);
          }
        }
      );
    }
  }
}
