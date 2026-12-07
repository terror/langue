import { expect, test } from 'bun:test';

import { decode, deserialize, encode, serialize } from './share';

test('round trip', async () => {
  const state = { grammar: 'foo', input: 'bar é', tab: 'baz' };

  expect(await decode(await encode(state))).toEqual(state);
});

test('invalid', async () => {
  expect(await decode('foo')).toBeUndefined();
});

test('serialize', () => {
  const state = { grammar: 'foo', input: 'bar', tab: 'baz' };

  expect(deserialize(serialize(state))).toEqual(state);
});

test('deserialize invalid', () => {
  const case_ = (json: string) => expect(deserialize(json)).toBeUndefined();

  case_('foo');
  case_('{"g":"foo","i":"bar"}');
});
