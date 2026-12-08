use super::*;

#[derive(Default)]
pub(crate) struct Skeleton<'a> {
  pub(crate) bindings: BTreeMap<usize, &'a Binding>,
  pub(crate) kinds: Vec<SyntaxKind>,
  nodes: Vec<Range<usize>>,
  scopes: Vec<Range<usize>>,
}

impl Skeleton<'_> {
  pub(crate) fn candidates(
    &self,
    language: &Language,
    index: usize,
    names: &BTreeMap<usize, String>,
    resolved: &BTreeMap<usize, usize>,
  ) -> Vec<(String, Option<usize>)> {
    match self.bindings.get(&index) {
      Some(Binding::Definition { .. }) => names
        .get(&index)
        .map_or_else(Vec::new, |name| vec![(name.clone(), None)]),
      Some(Binding::Reference {
        kinds,
        member: false,
        ..
      }) => self.lexical(language, index, kinds, names),
      Some(Binding::Reference {
        kinds,
        member: true,
        ..
      }) => self.members(language, index, kinds, names, resolved),
      Some(Binding::Import) | None => Vec::new(),
    }
  }

  fn definitions(
    &self,
    language: &Language,
    index: usize,
    kinds: &[usize],
  ) -> impl Iterator<Item = (usize, Option<Placement>)> {
    self
      .bindings
      .iter()
      .filter_map(move |(&definition, binding)| {
        let Binding::Definition {
          kind, placement, ..
        } = binding
        else {
          return None;
        };

        let hoisted = language.kinds[*kind].visibility == Visibility::Hoisted;

        let ended = Self::enclosing(&self.nodes, definition)
          .first()
          .is_some_and(|node| node.end <= index);

        (kinds.contains(kind) && (hoisted || ended))
          .then_some((definition, *placement))
      })
  }

  fn enclosing(ranges: &[Range<usize>], index: usize) -> Vec<Range<usize>> {
    let mut enclosing = ranges
      .iter()
      .filter(|range| range.contains(&index))
      .cloned()
      .collect::<Vec<Range<usize>>>();

    enclosing.sort_by_key(|range| range.end - range.start);

    enclosing
  }

  fn lexical(
    &self,
    language: &Language,
    index: usize,
    kinds: &[usize],
    names: &BTreeMap<usize, String>,
  ) -> Vec<(String, Option<usize>)> {
    let builtins = kinds
      .iter()
      .flat_map(|kind| &language.kinds[*kind].builtins)
      .collect::<BTreeSet<&String>>()
      .into_iter()
      .map(|builtin| (builtin.clone(), None));

    let definitions = self
      .definitions(language, index, kinds)
      .filter(|(definition, placement)| {
        self.scope(*definition, *placement).contains(&index)
      })
      .filter_map(|(definition, _)| {
        Some((names.get(&definition)?.clone(), Some(definition)))
      });

    builtins.chain(definitions).collect()
  }

  fn members(
    &self,
    language: &Language,
    index: usize,
    kinds: &[usize],
    names: &BTreeMap<usize, String>,
    resolved: &BTreeMap<usize, usize>,
  ) -> Vec<(String, Option<usize>)> {
    let Some(owner) = self
      .bindings
      .range(..index)
      .rev()
      .find(|(_, binding)| matches!(binding, Binding::Reference { .. }))
      .and_then(|(qualifier, _)| resolved.get(qualifier))
    else {
      return Vec::new();
    };

    let Some(Binding::Definition {
      placement: Some(Placement::Members),
      ..
    }) = self.bindings.get(owner)
    else {
      return Vec::new();
    };

    let members = self.scope(*owner, None);

    self
      .definitions(language, index, kinds)
      .filter(|(definition, placement)| {
        self.scope(*definition, *placement) == members
      })
      .filter_map(|(definition, _)| {
        Some((names.get(&definition)?.clone(), Some(definition)))
      })
      .collect()
  }

  pub(crate) fn node(
    &mut self,
    language: &Language,
    kind: SyntaxKind,
    start: usize,
  ) {
    let range = start..self.kinds.len();

    if language.scope(kind) {
      self.scopes.push(range.clone());
    }

    self.nodes.push(range);
  }

  fn scope(&self, index: usize, placement: Option<Placement>) -> Range<usize> {
    let mut scopes = Self::enclosing(&self.scopes, index);

    scopes.push(0..usize::MAX);

    let depth = usize::from(placement.is_some()).min(scopes.len() - 1);

    scopes.swap_remove(depth)
  }
}
