import { expect, test } from 'bun:test';

import { rust } from './rust';

test('rust', () => {
  expect(rust('fn foo() -> Bar { "baz" }')).toEqual([
    { from: 0, name: 'keyword', to: 2 },
    { from: 3, name: 'function', to: 6 },
    { from: 12, name: 'type', to: 15 },
    { from: 18, name: 'string', to: 23 },
  ]);
});
