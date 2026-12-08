import { expect, test } from 'bun:test';

import { transport } from './lsp';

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
