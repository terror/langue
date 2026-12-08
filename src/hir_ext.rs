use super::*;

pub(crate) trait HirExt {
  fn blocks(&self) -> Vec<hir::ClassUnicode>;

  fn derivative(&self, character: char) -> hir::Hir;

  fn fails(&self) -> bool;

  fn leading(&self) -> Vec<hir::ClassUnicode>;

  fn nullable(&self) -> bool;
}

impl HirExt for hir::Hir {
  fn blocks(&self) -> Vec<hir::ClassUnicode> {
    let mut blocks = Vec::<hir::ClassUnicode>::new();

    for class in self.leading() {
      let mut rest = class.clone();

      let mut next = Vec::new();

      for block in blocks {
        let mut inside = block.clone();
        inside.intersect(&class);

        let mut outside = block;
        outside.difference(&class);

        rest.difference(&inside);

        next.extend(
          [inside, outside]
            .into_iter()
            .filter(|block| !block.ranges().is_empty()),
        );
      }

      if !rest.ranges().is_empty() {
        next.push(rest);
      }

      blocks = next;
    }

    blocks
  }

  fn derivative(&self, character: char) -> hir::Hir {
    match self.kind() {
      hir::HirKind::Alternation(alternatives) => alternation(
        alternatives
          .iter()
          .map(|alternative| alternative.derivative(character))
          .collect(),
      ),
      hir::HirKind::Capture(capture) => capture.sub.derivative(character),
      hir::HirKind::Class(class) => {
        let contains = match class {
          hir::Class::Bytes(class) => class
            .to_unicode_class()
            .is_some_and(|class| contains(&class, character)),
          hir::Class::Unicode(class) => contains(class, character),
        };

        if contains {
          hir::Hir::empty()
        } else {
          hir::Hir::fail()
        }
      }
      hir::HirKind::Concat(elements) => {
        let Some((first, rest)) = elements.split_first() else {
          return hir::Hir::fail();
        };

        let rest = hir::Hir::concat(rest.to_vec());

        let head = concat(vec![first.derivative(character), rest.clone()]);

        if first.nullable() {
          alternation(vec![head, rest.derivative(character)])
        } else {
          head
        }
      }
      hir::HirKind::Empty | hir::HirKind::Look(_) => hir::Hir::fail(),
      hir::HirKind::Literal(hir::Literal(bytes)) => {
        let mut buffer = [0; 4];

        match bytes.strip_prefix(character.encode_utf8(&mut buffer).as_bytes())
        {
          Some(rest) => hir::Hir::literal(rest),
          None => hir::Hir::fail(),
        }
      }
      hir::HirKind::Repetition(repetition) => {
        let max = match repetition.max {
          Some(0) => return hir::Hir::fail(),
          Some(max) => Some(max - 1),
          None => None,
        };

        concat(vec![
          repetition.sub.derivative(character),
          hir::Hir::repetition(hir::Repetition {
            greedy: repetition.greedy,
            max,
            min: repetition.min.saturating_sub(1),
            sub: repetition.sub.clone(),
          }),
        ])
      }
    }
  }

  fn fails(&self) -> bool {
    self.properties().minimum_len().is_none()
  }

  fn leading(&self) -> Vec<hir::ClassUnicode> {
    match self.kind() {
      hir::HirKind::Alternation(alternatives) => {
        alternatives.iter().flat_map(HirExt::leading).collect()
      }
      hir::HirKind::Capture(capture) => capture.sub.leading(),
      hir::HirKind::Class(hir::Class::Bytes(class)) => {
        class.to_unicode_class().into_iter().collect()
      }
      hir::HirKind::Class(hir::Class::Unicode(class)) => vec![class.clone()],
      hir::HirKind::Concat(elements) => {
        let mut leading = Vec::new();

        for element in elements {
          leading.extend(element.leading());

          if !element.nullable() {
            break;
          }
        }

        leading
      }
      hir::HirKind::Empty | hir::HirKind::Look(_) => Vec::new(),
      hir::HirKind::Literal(hir::Literal(bytes)) => str::from_utf8(bytes)
        .ok()
        .and_then(|text| text.chars().next())
        .map(|character| {
          hir::ClassUnicode::new([hir::ClassUnicodeRange::new(
            character, character,
          )])
        })
        .into_iter()
        .collect(),
      hir::HirKind::Repetition(repetition) => repetition.sub.leading(),
    }
  }

  fn nullable(&self) -> bool {
    self.properties().minimum_len() == Some(0)
  }
}

fn alternation(alternatives: Vec<hir::Hir>) -> hir::Hir {
  hir::Hir::alternation(
    alternatives
      .into_iter()
      .filter(|alternative| !alternative.fails())
      .collect(),
  )
}

fn concat(elements: Vec<hir::Hir>) -> hir::Hir {
  if elements.iter().any(HirExt::fails) {
    hir::Hir::fail()
  } else {
    hir::Hir::concat(elements)
  }
}

fn contains(class: &hir::ClassUnicode, character: char) -> bool {
  class
    .ranges()
    .iter()
    .any(|range| range.start() <= character && character <= range.end())
}
