use super::*;

define_lint! {
  MemberWithoutMembersLint {
    severity: Warning,
  }
}

impl MemberWithoutMembersLint {
  fn run(context: &Context) -> Vec<Diagnostic> {
    let directives = context
      .grammar()
      .annotations()
      .into_iter()
      .filter_map(|(_, annotation)| annotation.directive())
      .collect::<Vec<Directive>>();

    let members = directives.iter().any(|directive| {
      matches!(
        directive,
        Directive::Def {
          placement: Some((Placement::Members, _)),
          ..
        }
      )
    });

    if members {
      return Vec::new();
    }

    directives
      .into_iter()
      .filter_map(|directive| match directive {
        Directive::Ref {
          member: Some(member),
          ..
        } => Some(Diagnostic::new(
          "`member` reference cannot resolve without a `@def` with `members`",
          member.range(),
        )),
        _ => None,
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn members() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, members) '.' baz @ref(bar, member);",
    )
    .run();
  }

  #[test]
  fn without_members() {
    AnalyzerTest::new(
      "grammar foo; kind bar: hoisted; token baz = /qux/; Quux @scope = baz @def(bar, outer) '.' baz @ref(bar, member);",
    )
    .warning(
      "`member` reference cannot resolve without a `@def` with `members`",
      104..110,
    )
    .run();
  }
}
