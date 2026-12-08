use super::*;

pub(crate) struct MessageEntry {
  pub(crate) input: Option<String>,
  pub(crate) message: Option<String>,
  pub(crate) range: Range<usize>,
}

impl MessageEntry {
  fn new(lines: &[(usize, &str)]) -> Option<Self> {
    let (first, _) = lines.first()?;

    let (last, line) = lines.last()?;

    let mut input = Vec::new();

    let mut message = Vec::new();

    for (_, line) in lines {
      if line.starts_with('#') {
        continue;
      }

      match line.strip_prefix('>') {
        Some(rest) => input.push(rest.strip_prefix(' ').unwrap_or(rest)),
        None => message.push(line.trim()),
      }
    }

    if input.is_empty() && message.is_empty() {
      return None;
    }

    Some(Self {
      input: (!input.is_empty()).then(|| input.join("\n")),
      message: (!message.is_empty()).then(|| message.join(" ")),
      range: *first..last + line.len(),
    })
  }

  pub(crate) fn parse(text: &str) -> Vec<Self> {
    let mut entries = Vec::new();

    let mut lines = Vec::new();

    let mut offset = 0;

    for line in text.split_inclusive('\n') {
      let content = line.trim_end_matches(['\n', '\r']);

      if content.trim().is_empty() {
        entries.extend(Self::new(&lines));
        lines.clear();
      } else {
        lines.push((offset, content));
      }

      offset += line.len();
    }

    entries.extend(Self::new(&lines));

    entries
  }
}
