import { expect, test } from 'bun:test';

import { segments } from './message';

test('segments', () => {
  expect(segments('foo `bar` baz')).toEqual([
    { code: false, text: 'foo ' },
    { code: true, text: 'bar' },
    { code: false, text: ' baz' },
  ]);
});
