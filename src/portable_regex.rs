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

    let mut class = false;

    while let Some(character) = characters.next() {
      let rest = characters.as_str();

      match character {
        '\\' => {
          characters.next();
        }
        '[' => class = true,
        ']' => class = false,
        '('
          if !class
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
}
