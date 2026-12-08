import { expect, test } from 'bun:test';

import { step } from './menu';

test('step', () => {
  const cases: [string, number, number | undefined][] = [
    ['ArrowDown', -1, 0],
    ['ArrowDown', 1, 2],
    ['ArrowDown', 2, 0],
    ['ArrowUp', -1, 2],
    ['ArrowUp', 0, 2],
    ['ArrowUp', 2, 1],
    ['End', 0, 2],
    ['Home', 2, 0],
    ['Enter', 1, undefined],
  ];

  for (const [key, index, expected] of cases) {
    expect(step(key, index, 3)).toBe(expected);
  }
});
