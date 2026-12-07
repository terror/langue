import { expect, test } from 'bun:test';

import { position } from './position';

test('position', () => {
  const case_ = (offset: number, line: number, column: number) =>
    expect(position('foo\nbar', offset)).toEqual({ column, line });

  case_(0, 1, 1);
  case_(3, 1, 4);
  case_(4, 2, 1);
  case_(6, 2, 3);
});
