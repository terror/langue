use super::*;

#[derive(Debug)]
pub struct Annotation<'src> {
  pub(crate) arguments: Vec<Argument<'src>>,
  pub(crate) name: Token<'src>,
}

impl<'src> Annotation<'src> {
  pub(crate) fn directive(&self) -> Option<Directive<'src>> {
    let name = |argument: &Argument<'src>| match argument {
      Argument { key: None, values } => match values.as_slice() {
        [token] if token.kind == TokenKind::Ident => Some(*token),
        _ => None,
      },
      Argument { key: Some(_), .. } => None,
    };

    let names = |argument: &Argument<'src>| {
      (argument.key.is_none()
        && argument
          .values
          .iter()
          .all(|token| token.kind == TokenKind::Ident))
      .then(|| argument.values.clone())
    };

    let field = |argument: &Argument<'src>| match argument {
      Argument {
        key: Some(key),
        values,
      } if key.text == "in" => match values.as_slice() {
        [token] if token.kind == TokenKind::Ident => Some(*token),
        _ => None,
      },
      _ => None,
    };

    match (self.kind()?, self.arguments.as_slice()) {
      (AnnotationKind::Builtin, [argument]) => Some(Directive::Builtin {
        names: names(argument)?,
      }),
      (AnnotationKind::Contextual, []) => Some(Directive::Contextual),
      (AnnotationKind::Def, [kind]) => Some(Directive::Def {
        kind: name(kind)?,
        placement: None,
      }),
      (AnnotationKind::Def, [kind, placement]) => {
        let placement = name(placement)?;

        Some(Directive::Def {
          kind: name(kind)?,
          placement: Some((placement.text.parse().ok()?, placement)),
        })
      }
      (AnnotationKind::Entry, []) => Some(Directive::Entry),
      (AnnotationKind::Export, []) => Some(Directive::Export),
      (AnnotationKind::Greedy, []) => Some(Directive::Greedy),
      (AnnotationKind::Highlight, [highlight]) => Some(Directive::Highlight {
        name: name(highlight)?,
      }),
      (AnnotationKind::Import, []) => Some(Directive::Import),
      (AnnotationKind::Inline, []) => Some(Directive::Inline),
      (AnnotationKind::Mode, [modes]) => Some(Directive::Mode {
        modes: names(modes)?,
      }),
      (AnnotationKind::Pop, []) => Some(Directive::Pop),
      (AnnotationKind::Prec, [precedence, fixity]) => {
        let Argument { key: None, values } = precedence else {
          return None;
        };

        let [precedence] = values.as_slice() else {
          return None;
        };

        if precedence.kind != TokenKind::Number {
          return None;
        }

        Some(Directive::Prec {
          fixity: name(fixity)?.text.parse().ok()?,
          precedence: precedence.text.parse().ok()?,
        })
      }
      (AnnotationKind::Push, [mode]) => {
        Some(Directive::Push { mode: name(mode)? })
      }
      (AnnotationKind::Ref, [kinds]) => Some(Directive::Ref {
        field: None,
        kinds: names(kinds)?,
        member: None,
      }),
      (AnnotationKind::Ref, [kinds, qualifier]) => {
        let kinds = names(kinds)?;

        if let Some(field) = field(qualifier) {
          return Some(Directive::Ref {
            field: Some(field),
            kinds,
            member: None,
          });
        }

        Some(Directive::Ref {
          field: None,
          kinds,
          member: Some(
            name(qualifier).filter(|member| member.text == "member")?,
          ),
        })
      }
      (AnnotationKind::Scope, []) => Some(Directive::Scope),
      (AnnotationKind::Type, []) => Some(Directive::Type),
      (AnnotationKind::Unused, []) => Some(Directive::Unused),
      _ => None,
    }
  }

  pub(crate) fn kind(&self) -> Option<AnnotationKind> {
    self.name.text.parse().ok()
  }
}
