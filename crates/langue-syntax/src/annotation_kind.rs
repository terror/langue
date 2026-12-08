use super::*;

impl AnnotationKind {
  pub(crate) fn applies(self, target: AnnotationTarget) -> bool {
    match self {
      Self::Builtin | Self::Export | Self::Unused => {
        target == AnnotationTarget::Kind
      }
      Self::Def | Self::Immediate | Self::Import | Self::Ref | Self::Type => {
        target == AnnotationTarget::Item
      }
      Self::Entry | Self::Inline | Self::Scope => {
        target == AnnotationTarget::Rule
      }
      Self::Greedy => target == AnnotationTarget::Repetition,
      Self::Contextual
      | Self::Highlight
      | Self::Mode
      | Self::Pop
      | Self::Push => target == AnnotationTarget::Token,
      Self::Inject => {
        matches!(target, AnnotationTarget::Mode | AnnotationTarget::Token)
      }
      Self::Prec => target == AnnotationTarget::Alternative,
    }
  }

  pub(crate) fn binds_token(self) -> bool {
    matches!(self, Self::Def | Self::Import | Self::Ref)
  }

  pub(crate) fn usage(self) -> &'static str {
    match self {
      Self::Builtin => "`@builtin` expects names separated by `|`",
      Self::Contextual => "`@contextual` takes no arguments",
      Self::Def => {
        "`@def` expects a kind and optionally `outer`, `members`, `rebind` or `scope: field`"
      }
      Self::Entry => "`@entry` takes no arguments",
      Self::Export => "`@export` takes no arguments",
      Self::Greedy => "`@greedy` takes no arguments",
      Self::Highlight => "`@highlight` expects a highlight name",
      Self::Immediate => "`@immediate` takes no arguments",
      Self::Import => "`@import` takes no arguments",
      Self::Inject => "`@inject` expects a language name",
      Self::Inline => "`@inline` takes no arguments",
      Self::Mode => "`@mode` expects modes separated by `|`",
      Self::Pop => "`@pop` takes no arguments",
      Self::Prec => {
        "`@prec` expects a precedence and `left`, `right`, `prefix` or `postfix`"
      }
      Self::Push => "`@push` expects a mode",
      Self::Ref => {
        "`@ref` expects kinds separated by `|` and optionally `member` or `in: field`"
      }
      Self::Scope => "`@scope` takes no arguments",
      Self::Type => "`@type` takes no arguments",
      Self::Unused => "`@unused` takes no arguments",
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::fs};

  #[test]
  fn documented() {
    let annotations = fs::read_to_string("../../docs/annotations.md").unwrap();

    for kind in AnnotationKind::VARIANTS {
      assert!(
        annotations.contains(&format!("`@{kind}")),
        "`@{kind}` is missing from docs/annotations.md",
      );
    }
  }
}
