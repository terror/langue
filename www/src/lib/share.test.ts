import { expect, test } from 'bun:test';

import { decode, deserialize, encode, serialize } from './share';

const state = {
  files: [
    { name: 'foo.bar', text: 'baz é' },
    { name: 'qux.bar', text: 'quux' },
  ],
  grammars: [
    { name: 'foo.langue', text: 'bar' },
    { name: 'baz.langue', text: 'qux' },
  ],
  tab: 'lark' as const,
};

test('round trip', async () => {
  expect(await decode(await encode(state))).toEqual(state);
});

test('invalid', async () => {
  expect(await decode('foo')).toBeUndefined();
});

test('serialize', () => {
  expect(deserialize(serialize(state))).toEqual(state);
});

test('deserialize single input', () => {
  expect(deserialize('{"g":"foo","i":"bar","tab":"lark"}')).toEqual({
    files: [{ name: 'input', text: 'bar' }],
    grammars: [{ name: 'grammar.langue', text: 'foo' }],
    tab: 'lark',
  });
});

test('deserialize invalid', () => {
  const case_ = (json: string) => expect(deserialize(json)).toBeUndefined();

  case_('foo');
  case_('{"g":"foo","i":"bar"}');
  case_('{"g":"foo","i":"bar","tab":"baz"}');
  case_('{"f":[],"g":"foo","tab":"lark"}');
  case_('{"f":[["foo"]],"g":"foo","tab":"lark"}');
  case_('{"f":[["foo",1]],"g":"foo","tab":"lark"}');
  case_('{"f":[["foo","bar"]],"g":[],"tab":"lark"}');
});
