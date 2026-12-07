use super::*;

#[derive(Debug)]
pub(crate) struct Annotation<'src> {
  pub(crate) arguments: Vec<Vec<Token<'src>>>,
  pub(crate) name: Token<'src>,
}

impl<'src> Annotation<'src> {
  pub(crate) fn directive(&self) -> Option<Directive<'src>> {
    let name = |argument: &[Token<'src>]| match argument {
      [token] if token.kind == TokenKind::Ident => Some(*token),
      _ => None,
    };

    match (self.kind()?, self.arguments.as_slice()) {
      (AnnotationKind::Contextual, []) => Some(Directive::Contextual),
      (AnnotationKind::Def, [kind]) => Some(Directive::Def {
        kind: name(kind)?,
        outer: None,
      }),
      (AnnotationKind::Def, [kind, outer]) => Some(Directive::Def {
        kind: name(kind)?,
        outer: Some(name(outer).filter(|outer| outer.text == "outer")?),
      }),
      (AnnotationKind::Entry, []) => Some(Directive::Entry),
      (AnnotationKind::Highlight, [highlight]) => Some(Directive::Highlight {
        name: name(highlight)?,
      }),
      (AnnotationKind::Inline, []) => Some(Directive::Inline),
      (AnnotationKind::Prec, [precedence, fixity]) => {
        let [precedence] = precedence.as_slice() else {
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
      (AnnotationKind::Ref, [kinds])
        if kinds.iter().all(|kind| kind.kind == TokenKind::Ident) =>
      {
        Some(Directive::Ref {
          kinds: kinds.clone(),
        })
      }
      (AnnotationKind::Scope, []) => Some(Directive::Scope),
      _ => None,
    }
  }

  pub(crate) fn kind(&self) -> Option<AnnotationKind> {
    self.name.text.parse().ok()
  }
}
