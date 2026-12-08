import { expect, test } from 'bun:test';

import { type Output, playgroundTab } from './demo';
import type { Tab } from './share';

test('playground tab', () => {
  const cases: [Output, Tab][] = [
    ['tree', 'tree'],
    ['formatted', 'tree'],
    ['rust', 'rust'],
    ['textmate', 'tree'],
    ['gbnf', 'gbnf'],
  ];

  for (const [output, tab] of cases) {
    expect(playgroundTab(output)).toBe(tab);
  }
});
