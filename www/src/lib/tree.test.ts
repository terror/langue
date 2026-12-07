import { expect, test } from 'bun:test';

import { find, nodeAt, rows } from './tree';
import type { Node } from './types';

const token = (kind: string, from: number, to: number): Node => ({
  children: [],
  from,
  kind,
  to,
  token: true,
});

const node = (kind: string, from: number, to: number, children: Node[]) => ({
  children,
  from,
  kind,
  to,
  token: false,
});

const input = 'foo bar';

const tree = node('ROOT', 0, 7, [
  node('Foo', 0, 3, [token('name', 0, 3)]),
  token('space', 3, 4),
  node('Bar', 4, 7, [node('Baz', 4, 7, [token('name', 4, 7)])]),
]);

test('rows', () => {
  expect(
    rows(tree, input, new Set(['0.1'])).map(
      ({ depth, expandable, expanded, id, inline, parent }) => ({
        depth,
        expandable,
        expanded,
        id,
        inline: inline?.kind,
        parent,
      })
    )
  ).toEqual([
    {
      depth: 0,
      expandable: true,
      expanded: true,
      id: '0',
      inline: undefined,
      parent: undefined,
    },
    {
      depth: 1,
      expandable: false,
      expanded: false,
      id: '0.0',
      inline: 'name',
      parent: '0',
    },
    {
      depth: 1,
      expandable: true,
      expanded: false,
      id: '0.1',
      inline: undefined,
      parent: '0',
    },
  ]);
});

test('find', () => {
  expect(find(tree, input, '0.1.0')?.kind).toBe('Baz');
});

test('node at', () => {
  expect(nodeAt(tree, input, 5)).toBe('0.1.0');
});
