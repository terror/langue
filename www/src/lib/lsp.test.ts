import { Text } from '@codemirror/state';
import { expect, test } from 'bun:test';

import {
  edits,
  expansion,
  fixes,
  folds,
  links,
  occurrences,
  published,
  symbols,
  transport,
} from './lsp';
import { Severity } from './types';

test('transport', async () => {
  const received: string[] = [];
  const handler = (message: string) => received.push(message);

  const connection = transport({
    handle: (message) => [`${message}bar`, `${message}baz`],
  });

  connection.subscribe(handler);
  connection.send('foo');
  await Promise.resolve();

  expect(received).toEqual(['foobar', 'foobaz']);

  connection.unsubscribe(handler);
  connection.send('qux');
  await Promise.resolve();

  expect(received).toEqual(['foobar', 'foobaz']);
});

test('published', () => {
  const document = {
    diagnostics: [{ from: 0, message: 'foo', severity: Severity.Error, to: 1 }],
    highlights: [{ from: 0, name: 'bar', to: 1 }],
  };

  expect(
    published(
      { document: (uri) => (uri === 'file:///foo' ? document : undefined) },
      [
        '{"id":0,"result":null}',
        '{"method":"window/logMessage","params":{"message":"bar"}}',
        '{"method":"textDocument/publishDiagnostics","params":{"diagnostics":[],"uri":"file:///foo"}}',
      ]
    )
  ).toEqual([{ document, uri: 'file:///foo' }]);
});

test('fixes', () => {
  const doc = Text.of(['foo', 'bar baz']);

  const range = (line: number, start: number, end: number) => ({
    end: { character: end, line },
    start: { character: start, line },
  });

  const action = (
    kind: string,
    diagnostic: ReturnType<typeof range>,
    uris: string[]
  ) => ({
    diagnostics: [{ range: diagnostic }],
    edit: {
      changes: Object.fromEntries(
        uris.map((uri) => [uri, [{ newText: 'qux', range: range(1, 0, 3) }]])
      ),
    },
    kind,
    title: `${kind} ${uris.join(' ')}`,
  });

  const requests: unknown[] = [];

  const server = {
    handle: (message: string) => {
      requests.push(JSON.parse(message));

      return [
        JSON.stringify({
          id: 'fixes',
          result: [
            action('quickfix', range(1, 4, 7), ['file:///foo']),
            action('quickfix', range(0, 0, 3), ['file:///foo']),
            action('refactor', range(1, 4, 7), ['file:///foo']),
            action('quickfix', range(1, 4, 7), ['file:///foo', 'file:///bar']),
          ],
        }),
      ];
    },
  };

  expect(
    fixes(server, 'file:///foo', doc, {
      from: 8,
      message: 'foo',
      severity: Severity.Error,
      to: 11,
    })
  ).toEqual([
    {
      changes: [{ from: 4, insert: 'qux', to: 7 }],
      doc,
      title: 'quickfix file:///foo',
    },
  ]);

  expect(requests).toEqual([
    {
      id: 'fixes',
      jsonrpc: '2.0',
      method: 'textDocument/codeAction',
      params: {
        context: { diagnostics: [] },
        range: range(1, 4, 7),
        textDocument: { uri: 'file:///foo' },
      },
    },
  ]);
});

test('symbols', () => {
  const doc = Text.of(['foo', 'bar baz']);

  const range = (line: number, start: number, end: number) => ({
    end: { character: end, line },
    start: { character: start, line },
  });

  const requests: unknown[] = [];

  const server = {
    handle: (message: string) => {
      requests.push(JSON.parse(message));

      return [
        JSON.stringify({
          id: 'symbols',
          result: [
            {
              children: [
                { kind: 13, name: 'baz', selectionRange: range(1, 4, 7) },
              ],
              kind: 12,
              name: 'foo',
              selectionRange: range(0, 0, 3),
            },
            { kind: 99, name: 'bar', selectionRange: range(1, 0, 3) },
          ],
        }),
      ];
    },
  };

  expect(symbols(server, 'file:///foo', doc)).toEqual([
    {
      children: [
        { children: [], from: 8, kind: 'variable', name: 'baz', to: 11 },
      ],
      from: 0,
      kind: 'function',
      name: 'foo',
      to: 3,
    },
    { children: [], from: 4, kind: 'symbol', name: 'bar', to: 7 },
  ]);

  expect(requests).toEqual([
    {
      id: 'symbols',
      jsonrpc: '2.0',
      method: 'textDocument/documentSymbol',
      params: { textDocument: { uri: 'file:///foo' } },
    },
  ]);
});

test('edits', () => {
  const foo = Text.of(['foo', 'bar']);
  const bar = Text.of(['baz']);

  const range = (line: number, start: number, end: number) => ({
    end: { character: end, line },
    start: { character: start, line },
  });

  const docs: Record<string, Text> = { 'file:///bar': bar, 'file:///foo': foo };

  const action = (uris: string[]) => ({
    edit: {
      changes: Object.fromEntries(
        uris.map((uri) => [uri, [{ newText: 'qux', range: range(0, 1, 2) }]])
      ),
    },
    title: 'quux',
  });

  const doc = (uri: string) => docs[uri];

  expect(edits(action(['file:///foo', 'file:///bar']), doc)).toEqual([
    { changes: [{ from: 1, insert: 'qux', to: 2 }], uri: 'file:///foo' },
    { changes: [{ from: 1, insert: 'qux', to: 2 }], uri: 'file:///bar' },
  ]);
  expect(edits(action(['file:///foo', 'file:///baz']), doc)).toBeUndefined();
  expect(edits({ title: 'quux' }, doc)).toBeUndefined();
});

test('occurrences', () => {
  const doc = Text.of(['foo', 'bar baz']);

  const range = (line: number, start: number, end: number) => ({
    range: {
      end: { character: end, line },
      start: { character: start, line },
    },
  });

  const ranges = (highlights: ReturnType<typeof range>[] | null) => {
    const result: [number, number][] = [];
    occurrences(doc, highlights).between(0, doc.length, (from, to) => {
      result.push([from, to]);
    });
    return result;
  };

  expect(ranges([range(1, 4, 7), range(0, 0, 3)])).toEqual([
    [0, 3],
    [8, 11],
  ]);
  expect(ranges(null)).toEqual([]);
});

test('folds', () => {
  const doc = Text.of(['foo {', '  bar', '}', '# baz', '# qux']);

  expect(
    folds(doc, [
      { endLine: 2, startLine: 0 },
      { endLine: 4, kind: 'comment', startLine: 3 },
      { endLine: 1, startLine: 1 },
      { endLine: 9, startLine: 0 },
    ])
  ).toEqual([
    { from: 5, to: 12 },
    { from: 19, to: 25 },
  ]);
  expect(folds(doc, null)).toEqual([]);
});

test('expansion', () => {
  const doc = Text.of(['foo bar']);

  const range = (start: number, end: number) => ({
    end: { character: end, line: 0 },
    start: { character: start, line: 0 },
  });

  const chain = {
    parent: { parent: { range: range(0, 7) }, range: range(4, 7) },
    range: range(4, 5),
  };

  expect(expansion(doc, chain, 5, 5)).toEqual({ from: 4, to: 5 });
  expect(expansion(doc, chain, 4, 5)).toEqual({ from: 4, to: 7 });
  expect(expansion(doc, chain, 4, 7)).toEqual({ from: 0, to: 7 });
  expect(expansion(doc, chain, 0, 7)).toBeUndefined();
});

test('links', () => {
  const doc = Text.of(['foo "bar"']);

  const range = (start: number, end: number) => ({
    end: { character: end, line: 0 },
    start: { character: start, line: 0 },
  });

  const result: [number, number, unknown][] = [];

  links(doc, [
    { range: range(4, 9), target: 'file:///bar' },
    { range: range(0, 3) },
  ]).between(0, doc.length, (from, to, decoration) => {
    result.push([from, to, decoration.spec.attributes]);
  });

  expect(result).toEqual([[4, 9, { 'data-target': 'file:///bar' }]]);
  expect(links(doc, null).size).toBe(0);
});
