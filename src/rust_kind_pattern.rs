use super::*;

pub(crate) struct RustKindPattern<'a>(pub(crate) &'a [SyntaxKind]);

impl Display for RustKindPattern<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let mut runs = Vec::<(u16, u16)>::new();

    for kind in self.0 {
      match runs.last_mut() {
        Some((_, end)) if *end + 1 == kind.0 => *end = kind.0,
        _ => runs.push((kind.0, kind.0)),
      }
    }

    for (i, (start, end)) in runs.into_iter().enumerate() {
      if i > 0 {
        write!(f, " | ")?;
      }

      if start == end {
        write!(f, "{start}")?;
      } else {
        write!(f, "{start}..={end}")?;
      }
    }

    Ok(())
  }
}
