import { expect, test } from 'bun:test';

import { published, transport } from './lsp';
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
  const diagnostics = [
    { from: 0, message: 'foo', severity: Severity.Error, to: 1 },
  ];

  expect(
    published(
      { diagnostics: (uri) => (uri === 'file:///foo' ? diagnostics : []) },
      [
        '{"id":0,"result":null}',
        '{"method":"window/logMessage","params":{"message":"bar"}}',
        '{"method":"textDocument/publishDiagnostics","params":{"diagnostics":[],"uri":"file:///foo"}}',
      ]
    )
  ).toEqual([{ diagnostics, uri: 'file:///foo' }]);
});
