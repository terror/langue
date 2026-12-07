import { expect, test } from 'bun:test';

import { decode, deserialize, encode, serialize } from './share';

test('round trip', async () => {
  const state = { grammar: 'foo', input: 'bar é', tab: 'lark' as const };

  expect(await decode(await encode(state))).toEqual(state);
});

test('invalid', async () => {
  expect(await decode('foo')).toBeUndefined();
});

test('serialize', () => {
  const state = { grammar: 'foo', input: 'bar', tab: 'lark' as const };

  expect(deserialize(serialize(state))).toEqual(state);
});

test('deserialize invalid', () => {
  const case_ = (json: string) => expect(deserialize(json)).toBeUndefined();

  case_('foo');
  case_('{"g":"foo","i":"bar"}');
  case_('{"g":"foo","i":"bar","tab":"baz"}');
});
