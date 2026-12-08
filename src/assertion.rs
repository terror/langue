use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Assertion<'a> {
  Completion(Option<&'a str>),
  Definition(Option<&'a str>),
  Diagnostic {
    code: Option<&'a str>,
    message: Option<&'a str>,
    severity: Severity,
  },
  Goto(&'a str),
  Help(&'a str),
  Highlight(&'a str),
  Hover(&'a str),
  Label(&'a str),
  Reference(Option<&'a str>),
  Unresolved,
}

impl<'a> Assertion<'a> {
  fn diagnostic(severity: Severity, rest: &'a str) -> Result<Self, String> {
    let (code, rest) = match rest.strip_prefix('[') {
      Some(rest) => {
        let Some((code, rest)) = rest.split_once(']') else {
          return Err("expected `]` after code".into());
        };

        (Some(code.trim()), rest)
      }
      None => (None, rest),
    };

    let message = if rest.trim().is_empty() {
      None
    } else {
      Some(Self::message(&severity.to_string(), rest)?)
    };

    Ok(Self::Diagnostic {
      code,
      message,
      severity,
    })
  }

  fn goto(rest: &'a str) -> Result<Self, String> {
    match Self::name(rest, Self::Reference)? {
      Self::Reference(Some(label)) => Ok(Self::Goto(label)),
      _ => Err("expected a label after `definition`".into()),
    }
  }

  fn message(word: &str, rest: &'a str) -> Result<&'a str, String> {
    let message = rest
      .strip_prefix(':')
      .map(str::trim)
      .filter(|message| !message.is_empty());

    message.ok_or_else(|| format!("expected `:` and a message after `{word}`"))
  }

  fn name(
    rest: &'a str,
    name: fn(Option<&'a str>) -> Self,
  ) -> Result<Self, String> {
    match rest.split_whitespace().collect::<Vec<&str>>().as_slice() {
      [] => Ok(name(None)),
      [label] => Ok(name(Some(label))),
      [_, extra, ..] => Err(format!("unexpected `{extra}` after label")),
    }
  }

  pub(crate) fn parse(text: &'a str) -> Result<Self, String> {
    let (word, rest) = text
      .find([' ', '\t', '[', ':'])
      .map_or((text, ""), |end| text.split_at(end));

    match word {
      "" => Err("expected an assertion after carets".into()),
      "completion" if rest.trim().is_empty() => Ok(Self::Completion(None)),
      "completion" => Ok(Self::Completion(Some(Self::message(word, rest)?))),
      "def" => Self::name(rest, Self::Definition),
      "definition" => Self::goto(rest),
      "error" => Self::diagnostic(Severity::Error, rest),
      "help" => Ok(Self::Help(Self::message(word, rest)?)),
      "highlight" => Ok(Self::Highlight(Self::message(word, rest)?)),
      "hover" => Ok(Self::Hover(Self::message(word, rest)?)),
      "label" => Ok(Self::Label(Self::message(word, rest)?)),
      "ref" => Self::name(rest, Self::Reference),
      "unresolved" => match rest.split_whitespace().next() {
        Some(extra) => Err(format!("unexpected `{extra}` after `unresolved`")),
        None => Ok(Self::Unresolved),
      },
      "warning" => Self::diagnostic(Severity::Warning, rest),
      _ => Err(format!(
        "expected `def`, `ref`, `error`, `warning`, `label`, `help`, `hover`, `definition`, `completion`, `highlight` or `unresolved`, found `{word}`"
      )),
    }
  }
}
