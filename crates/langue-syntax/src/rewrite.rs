use super::*;

#[derive(Debug, Default, PartialEq)]
pub struct Rewrite {
  pub output: String,
  pub segments: Vec<Segment>,
}

impl Rewrite {
  #[must_use]
  pub fn input(&self, offset: usize) -> Option<usize> {
    let index = self
      .segments
      .partition_point(|segment| segment.output.end <= offset);

    let segment = self.segments.get(index)?;

    if segment.origin == Origin::Template || !segment.output.contains(&offset) {
      return None;
    }

    Some(segment.input.start + offset - segment.output.start)
  }

  pub(crate) fn insert(
    &mut self,
    offset: usize,
    text: &str,
    input: Range<usize>,
  ) {
    let index = self
      .segments
      .iter()
      .position(|segment| segment.output.start >= offset)
      .unwrap_or(self.segments.len());

    for segment in &mut self.segments[index..] {
      segment.output.start += text.len();
      segment.output.end += text.len();
    }

    self.segments.insert(
      index,
      Segment {
        input,
        origin: Origin::Template,
        output: offset..offset + text.len(),
      },
    );

    self.output.insert_str(offset, text);
  }

  #[must_use]
  pub fn output(&self, offset: usize) -> Option<usize> {
    self
      .segments
      .iter()
      .find(|segment| {
        segment.origin != Origin::Template && segment.input.contains(&offset)
      })
      .map(|segment| segment.output.start + offset - segment.input.start)
  }

  pub(crate) fn push(
    &mut self,
    text: &str,
    input: Range<usize>,
    origin: Origin,
  ) {
    if text.is_empty() {
      return;
    }

    let start = self.output.len();

    self.output.push_str(text);

    self.segments.push(Segment {
      input,
      origin,
      output: start..self.output.len(),
    });
  }

  pub fn replace(&mut self, range: Range<usize>, text: &str) {
    let delta = text.len().cast_signed() - range.len().cast_signed();

    for segment in &mut self.segments {
      if segment.output.start > range.start {
        segment.output.start =
          segment.output.start.saturating_add_signed(delta);
      }

      if segment.output.end >= range.end {
        segment.output.end = segment.output.end.saturating_add_signed(delta);
      }
    }

    self.output.replace_range(range, text);
  }
}
