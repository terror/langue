import { expect, test } from 'bun:test';

import { type Node, build, find, nodeAt, rows } from './tree';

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

test('build', () => {
  expect(
    build([
      { from: 0, kind: 'ROOT', to: 7, token: false },
      { from: 0, kind: 'Foo', parent: 0, to: 3, token: false },
      { from: 0, kind: 'name', parent: 1, to: 3, token: true },
      { from: 3, kind: 'space', parent: 0, to: 4, token: true },
      { from: 4, kind: 'Bar', parent: 0, to: 7, token: false },
      { from: 4, kind: 'Baz', parent: 4, to: 7, token: false },
      { from: 4, kind: 'name', parent: 5, to: 7, token: true },
    ])
  ).toEqual(tree);
});

test('find', () => {
  expect(find(tree, input, '0.1.0')?.kind).toBe('Baz');
});

test('node at', () => {
  expect(nodeAt(tree, input, 5)).toBe('0.1.0');
});
