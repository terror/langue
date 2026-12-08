use super::*;

pub(crate) struct TokenSlice {
  pub(crate) boundaries: Vec<Boundary>,
  pub(crate) groups: Vec<Group>,
}

impl TokenSlice {
  pub(crate) fn new(
    dfa: &ModeDfa,
    vocabulary: &Vocabulary,
    node: usize,
    state: StateID,
    open: bool,
  ) -> Self {
    let mut boundaries = Vec::new();

    let mut groups = Vec::<Group>::new();

    let mut paths = Vec::<(u8, Option<usize>)>::new();

    let mut stack = vec![Frame {
      accept: None,
      depth: 0,
      node,
      path: None,
      state,
    }];

    while let Some(frame) = stack.pop() {
      let mut crossing = Vec::new();

      for &(byte, child) in &vocabulary.nodes[frame.node].children {
        let next = dfa.next(frame.state, byte);

        if dfa.quit(next) || dfa.dead(next) || dfa.live(next).is_empty() {
          crossing.push((byte, child));
          continue;
        }

        let accept = dfa
          .accepting(next)
          .filter(|_| open || frame.depth > 0)
          .map(|kind| (kind, frame.depth))
          .or(frame.accept);

        let tokens = &vocabulary.nodes[child].tokens;

        if !tokens.is_empty() {
          let index = if let Some(index) =
            groups.iter().position(|group| group.state == next)
          {
            index
          } else {
            groups.push(Group {
              members: Vec::new(),
              state: next,
            });
            groups.len() - 1
          };

          groups[index]
            .members
            .extend(tokens.iter().map(|token| Member {
              accept,
              length: frame.depth + 1,
              token: *token,
            }));
        }

        paths.push((byte, frame.path));

        stack.push(Frame {
          accept,
          depth: frame.depth + 1,
          node: child,
          path: Some(paths.len() - 1),
          state: next,
        });
      }

      if crossing.is_empty() {
        continue;
      }

      let mut bytes = Vec::with_capacity(frame.depth);

      let mut path = frame.path;

      while let Some(index) = path {
        let (byte, parent) = paths[index];
        bytes.push(byte);
        path = parent;
      }

      bytes.reverse();

      boundaries.push(Boundary {
        accept: frame.accept,
        bytes,
        children: crossing,
        state: frame.state,
      });
    }

    Self { boundaries, groups }
  }
}
