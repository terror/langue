import { expect, test } from 'bun:test';

import { spans } from './spans';

test('spans', () => {
  expect(
    spans('foo bar baz', [
      { from: 8, name: 'qux', to: 11 },
      { from: 4, name: 'quux', to: 7 },
    ])
  ).toEqual([
    { text: 'foo ' },
    { name: 'quux', text: 'bar' },
    { text: ' ' },
    { name: 'qux', text: 'baz' },
  ]);
});
