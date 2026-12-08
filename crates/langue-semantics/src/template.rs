use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Template {
  name: Range<usize>,
  text: String,
  value: Range<usize>,
}

impl Template {
  pub(crate) fn instantiate(&self, name: &str, value: &str) -> (String, usize) {
    let text = format!(
      "{}{name}{}{value}{}",
      &self.text[..self.name.start],
      &self.text[self.name.end..self.value.start],
      &self.text[self.value.end..],
    );

    (text, self.value.start + name.len() - self.name.len())
  }

  pub(crate) fn len(&self) -> usize {
    self.text.len()
  }

  pub(crate) fn name(&self) -> usize {
    self.name.start
  }

  pub(crate) fn new(
    language: &Language,
    definition: Definition,
  ) -> Option<Self> {
    let token = definition.token();

    let (node, value) = definition
      .node()
      .ancestors()
      .take_while(|node| {
        node.parent().is_some() && !language.scope(node.kind())
      })
      .find_map(|node| {
        let value = node
          .children()
          .filter(|child| {
            child.text_range().start() >= token.text_range().end()
          })
          .last()?;

        Some((node, value))
      })?;

    let start = node.text_range().start();

    let relative = |range: TextRange| {
      usize::from(range.start() - start)..usize::from(range.end() - start)
    };

    Some(Self {
      name: relative(token.text_range()),
      text: node.to_string(),
      value: relative(value.text_range()),
    })
  }

  pub(crate) fn shape(&self) -> (String, String, String) {
    (
      self.text[..self.name.start].to_owned(),
      self.text[self.name.end..self.value.start].to_owned(),
      self.text[self.value.end..].to_owned(),
    )
  }
}
