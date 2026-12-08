use super::*;

pub(crate) struct PortableRegex<'src> {
  pub(crate) contents: &'src str,
  pub(crate) insensitive: bool,
}

impl<'src> PortableRegex<'src> {
  pub(crate) const UNSUPPORTED: &'static str =
    "inline regex flags or `(?P<name>...)` groups";

  pub(crate) fn new(contents: &'src str) -> Option<Self> {
    let (contents, insensitive) = match contents.strip_prefix("(?i)") {
      Some(contents) => (contents, true),
      None => (contents, false),
    };

    let mut characters = contents.chars();

    let mut in_class = false;

    while let Some(character) = characters.next() {
      let rest = characters.as_str();

      match character {
        '\\' => {
          characters.next();
        }
        '[' => in_class = true,
        ']' => in_class = false,
        '('
          if !in_class
            && rest.starts_with('?')
            && !rest.starts_with("?:")
            && !rest.starts_with("?<") =>
        {
          return None;
        }
        _ => {}
      }
    }

    Some(Self {
      contents,
      insensitive,
    })
  }

  pub(crate) fn ranges(perl: char) -> Vec<(char, char)> {
    let Ok(hir) = regex_syntax::parse(&format!("\\{perl}")) else {
      return Vec::new();
    };

    let hir::HirKind::Class(hir::Class::Unicode(class)) = hir.kind() else {
      return Vec::new();
    };

    class
      .ranges()
      .iter()
      .map(|range| (range.start(), range.end()))
      .collect()
  }

  pub(crate) fn translate(
    contents: &str,
    perl: impl Fn(bool, char) -> Option<String>,
  ) -> String {
    let mut output = String::new();

    let mut characters = contents.chars();

    let mut in_class = false;

    while let Some(character) = characters.next() {
      match character {
        '\\' => {
          let Some(escaped) = characters.next() else {
            output.push(character);
            break;
          };

          if let Some(replacement) = perl(in_class, escaped) {
            output.push_str(&replacement);
          } else {
            output.push(character);
            output.push(escaped);
          }
        }
        '[' => {
          in_class = true;
          output.push(character);
        }
        ']' => {
          in_class = false;
          output.push(character);
        }
        _ => output.push(character),
      }
    }

    output
  }
}
