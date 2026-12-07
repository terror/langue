import type { Highlight } from './types';

export type Span = {
  name?: string;
  text: string;
};

export const spans = (text: string, highlights: Highlight[]) => {
  const result: Span[] = [];

  let offset = 0;

  for (const highlight of [...highlights].sort((a, b) => a.from - b.from)) {
    if (highlight.from < offset) {
      continue;
    }

    if (highlight.from > offset) {
      result.push({ text: text.slice(offset, highlight.from) });
    }

    result.push({
      name: highlight.name,
      text: text.slice(highlight.from, highlight.to),
    });

    offset = highlight.to;
  }

  if (offset < text.length) {
    result.push({ text: text.slice(offset) });
  }

  return result;
};
