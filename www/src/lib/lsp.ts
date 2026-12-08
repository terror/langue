import {
  LSPClient,
  LSPPlugin,
  type Transport,
  Workspace,
  findReferencesKeymap,
  hoverTooltips,
  jumpToDefinitionKeymap,
  renameKeymap,
  serverCompletion,
} from '@codemirror/lsp-client';
import type { Extension, Text } from '@codemirror/state';
import { type EditorView, keymap } from '@codemirror/view';

import { LanguageServer } from './langue-wasm/langue_wasm.js';
import type { Document } from './types';

export type Callbacks = {
  display: (uri: string) => Promise<void>;
  publish: (uri: string, document: Document) => void;
};

export type Connection = {
  plugin: (uri: string) => Extension;
  sync: () => void;
};

type OpenFile = {
  doc: Text;
  getView: () => EditorView;
  languageId: string;
  uri: string;
  version: number;
};

class Files extends Workspace {
  files: OpenFile[] = [];

  #display: (uri: string) => Promise<void>;

  #versions = new Map<string, number>();

  constructor(client: LSPClient, display: (uri: string) => Promise<void>) {
    super(client);
    this.#display = display;
  }

  closeFile(uri: string) {
    if (!this.getFile(uri)) {
      return;
    }

    this.files = this.files.filter((file) => file.uri !== uri);
    this.client.didClose(uri);
  }

  async displayFile(uri: string) {
    const file = this.files.find((file) => file.uri === uri);

    if (!file) {
      return null;
    }

    await this.#display(uri);

    return file.getView();
  }

  openFile(uri: string, languageId: string, view: EditorView) {
    const file = {
      doc: view.state.doc,
      getView: () => view,
      languageId,
      uri,
      version: this.#version(uri),
    };

    this.files.push(file);
    this.client.didOpen(file);
  }

  syncFiles() {
    const updates: ReturnType<Workspace['syncFiles']>[number][] = [];

    for (const file of this.files) {
      const view = file.getView();
      const plugin = LSPPlugin.get(view);

      if (!plugin || plugin.unsyncedChanges.empty) {
        continue;
      }

      updates.push({
        changes: plugin.unsyncedChanges,
        file,
        prevDoc: file.doc,
      });
      file.doc = view.state.doc;
      file.version = this.#version(file.uri);
      plugin.clear();
    }

    return updates;
  }

  #version(uri: string) {
    const version = (this.#versions.get(uri) ?? -1) + 1;
    this.#versions.set(uri, version);
    return version;
  }
}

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

export const published = (
  server: Pick<LanguageServer, 'document'>,
  replies: string[]
) =>
  replies.flatMap((reply) => {
    const { method, params } = JSON.parse(reply) as {
      method?: string;
      params?: { uri: string };
    };

    if (method !== 'textDocument/publishDiagnostics' || !params) {
      return [];
    }

    return [
      {
        document: server.document(params.uri) as Document,
        uri: params.uri,
      },
    ];
  });

const ignore: Callbacks = {
  display: async () => {},
  publish: () => {},
};

export const connect = (
  grammar: string,
  { display, publish }: Callbacks = ignore
): Connection | undefined => {
  let server: LanguageServer;

  try {
    server = new LanguageServer(grammar);
  } catch {
    return undefined;
  }

  const client = new LSPClient({
    extensions: [
      hoverTooltips(),
      serverCompletion(),
      keymap.of([
        ...jumpToDefinitionKeymap,
        ...findReferencesKeymap,
        ...renameKeymap,
      ]),
    ],
    workspace: (client) => new Files(client, display),
  }).connect(
    transport({
      handle: (message) => {
        const replies = server.handle(message);

        const updates = published(server, replies);

        queueMicrotask(() => {
          for (const { document, uri } of updates) {
            publish(uri, document);
          }
        });

        return replies;
      },
    })
  );

  const plugins = new Map<string, Extension>();

  return {
    plugin: (uri) => {
      const existing = plugins.get(uri);

      if (existing) {
        return existing;
      }

      const plugin = client.plugin(uri, 'langue');
      plugins.set(uri, plugin);
      return plugin;
    },
    sync: () => client.sync(),
  };
};
