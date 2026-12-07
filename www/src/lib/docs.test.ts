import { expect, test } from 'bun:test';

import { headings, slugify } from './docs';

test('slugify', () => {
  expect(slugify('Foo and Bar!')).toBe('foo-and-bar');
});

test('headings', () => {
  expect(headings('foo\n## Bar baz\n```\n## qux\n```\n## Quux')).toEqual([
    { id: 'bar-baz', text: 'Bar baz' },
    { id: 'quux', text: 'Quux' },
  ]);
});
