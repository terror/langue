import { expect, test } from 'bun:test';

import { equal, renamable, untitled, uri } from './files';

test('equal', () => {
  const case_ = (right: [string, string][], expected: boolean) =>
    expect(
      equal(
        [{ name: 'foo', text: 'bar' }],
        right.map(([name, text]) => ({ name, text }))
      )
    ).toBe(expected);

  case_([['foo', 'bar']], true);
  case_([['foo', 'baz']], false);
  case_([['baz', 'bar']], false);
  case_([], false);
});

test('renamable', () => {
  const case_ = (name: string, expected: boolean) =>
    expect(renamable(['foo.bar'], name)).toBe(expected);

  case_('baz.bar', true);
  case_('foo/baz.bar', true);
  case_('foo.bar', false);
  case_('', false);
  case_(' baz', false);
  case_('foo/', false);
});

test('untitled', () => {
  const case_ = (names: string[], template: string, expected: string) =>
    expect(untitled(names, template)).toBe(expected);

  case_([], 'foo.bar', 'untitled.bar');
  case_(['untitled.bar'], 'foo.bar', 'untitled-2.bar');
  case_(['untitled.bar', 'untitled-2.bar'], 'foo.bar', 'untitled-3.bar');
  case_([], 'foo', 'untitled');
  case_([], '.foo', 'untitled');
});

test('uri', () => {
  expect(uri('foo.bar')).toBe('file:///foo.bar');
  expect(uri('foo/bar baz')).toBe('file:///foo/bar%20baz');
});
