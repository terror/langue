import { expect, test } from 'bun:test';

import { decode, encode } from './share';

test('round trip', async () => {
  const state = { grammar: 'foo', input: 'bar é', tab: 'baz' };

  expect(await decode(await encode(state))).toEqual(state);
});

test('invalid', async () => {
  expect(await decode('foo')).toBeUndefined();
});
