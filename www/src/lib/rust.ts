import { highlightTree, tagHighlighter, tags } from '@lezer/highlight';
import { parser } from '@lezer/rust';

import type { Highlight } from './types';

const highlighter = tagHighlighter([
  { class: 'keyword', tag: [tags.keyword, tags.self, tags.bool] },
  { class: 'string', tag: [tags.string, tags.character] },
  { class: 'number', tag: tags.number },
  { class: 'comment', tag: tags.comment },
  { class: 'type', tag: [tags.typeName, tags.namespace] },
  {
    class: 'function',
    tag: [tags.function(tags.variableName), tags.macroName],
  },
]);

export const rust = (text: string) => {
  const highlights: Highlight[] = [];

  highlightTree(parser.parse(text), highlighter, (from, to, name) => {
    highlights.push({ from, name, to });
  });

  return highlights;
};
