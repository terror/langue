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
    for backend in Backend::iter() {
      let directory = format!("tests/backends/{backend}/{}", example.name);

      let errors = format!("{directory}.errors");

      match backend.generate(example.grammar()) {
        Ok(artifacts) => {
          assert_absent(&errors);
          assert_directory(&directory, &artifacts);
        }
        Err(diagnostics) => {
          assert_absent(&directory);
          assert_file(&errors, &render(example.grammar(), &diagnostics));
        }
      }
    }
  }
}
