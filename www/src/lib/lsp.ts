import {
  LSPClient,
  type Transport,
  hoverTooltips,
  jumpToDefinitionKeymap,
  serverCompletion,
} from '@codemirror/lsp-client';
import type { Extension } from '@codemirror/state';
import { keymap } from '@codemirror/view';

import { LanguageServer } from './langue-wasm/langue_wasm.js';

export const transport = (
  server: Pick<LanguageServer, 'handle'>
): Transport => {
  let handlers: ((message: string) => void)[] = [];

  return {
    send: (message) => {
      const replies = server.handle(message);

      queueMicrotask(() => {
        for (const reply of replies) {
          for (const handler of handlers) {
            handler(reply);
          }
        }
      });
    },
    subscribe: (handler) => {
      handlers.push(handler);
    },
    unsubscribe: (handler) => {
      handlers = handlers.filter((existing) => existing !== handler);
    },
  };
};

export const connect = (grammar: string, uri: string): Extension => {
  let server: LanguageServer;

  try {
    server = new LanguageServer(grammar);
  } catch {
    return [];
  }

  const client = new LSPClient({
    extensions: [
      hoverTooltips(),
      serverCompletion(),
      keymap.of(jumpToDefinitionKeymap),
    ],
  }).connect(transport(server));

  return client.plugin(uri, 'langue');
};
