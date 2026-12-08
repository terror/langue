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
import type { Diagnostic, Document } from './types';

export type Callbacks = {
  display: (uri: string) => Promise<void>;
  publish: (uri: string, report: Report) => void;
};

export type Fix = {
  changes: { from: number; insert: string; to: number }[];
  doc: Text;
  title: string;
};

export type Fixed = Diagnostic & { fixes: Fix[] };

export type Outline = {
  children: Outline[];
  from: number;
  kind: string;
  name: string;
  to: number;
};

export type Report = Omit<Document, 'diagnostics'> & {
  diagnostics: Fixed[];
  symbols: Outline[];
};

type Position = { character: number; line: number };

type Range = { end: Position; start: Position };

type DocumentSymbol = {
  children?: DocumentSymbol[];
  kind: number;
  name: string;
  selectionRange: Range;
};

const kinds = [
  'file',
  'module',
  'namespace',
  'package',
  'class',
  'method',
  'property',
  'field',
  'constructor',
  'enum',
  'interface',
  'function',
  'variable',
  'constant',
  'string',
  'number',
  'boolean',
  'array',
  'object',
  'key',
  'null',
  'enum member',
  'struct',
  'event',
  'operator',
  'type parameter',
];

type CodeAction = {
  diagnostics?: { range: Range }[];
  edit?: { changes?: Record<string, { newText: string; range: Range }[]> };
  kind?: string;
  title: string;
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

const position = (doc: Text, offset: number): Position => {
  const line = doc.lineAt(offset);
  return { character: offset - line.from, line: line.number - 1 };
};

const offset = (doc: Text, { character, line }: Position) =>
  doc.line(line + 1).from + character;

const same = (a: Position, b: Position) =>
  a.line === b.line && a.character === b.character;

export const fixes = (
  server: Pick<LanguageServer, 'handle'>,
  uri: string,
  doc: Text,
  diagnostic: Diagnostic
): Fix[] => {
  const range = {
    end: position(doc, diagnostic.to),
    start: position(doc, diagnostic.from),
  };

  const [reply] = server.handle(
    JSON.stringify({
      id: 'fixes',
      jsonrpc: '2.0',
      method: 'textDocument/codeAction',
      params: { context: { diagnostics: [] }, range, textDocument: { uri } },
    })
  );

  if (reply === undefined) {
    return [];
  }

  const { result } = JSON.parse(reply) as { result?: CodeAction[] | null };

  return (result ?? []).flatMap((action) => {
    const changes = action.edit?.changes ?? {};

    const edits = changes[uri];

    const fixes = action.diagnostics?.some(
      (diagnostic) =>
        same(diagnostic.range.start, range.start) &&
        same(diagnostic.range.end, range.end)
    );

    if (
      action.kind !== 'quickfix' ||
      !fixes ||
      !edits ||
      Object.keys(changes).length !== 1
    ) {
      return [];
    }

    return [
      {
        changes: edits.map((edit) => ({
          from: offset(doc, edit.range.start),
          insert: edit.newText,
          to: offset(doc, edit.range.end),
        })),
        doc,
        title: action.title,
      },
    ];
  });
};

export const symbols = (
  server: Pick<LanguageServer, 'handle'>,
  uri: string,
  doc: Text
): Outline[] => {
  const [reply] = server.handle(
    JSON.stringify({
      id: 'symbols',
      jsonrpc: '2.0',
      method: 'textDocument/documentSymbol',
      params: { textDocument: { uri } },
    })
  );

  if (reply === undefined) {
    return [];
  }

  const { result } = JSON.parse(reply) as { result?: DocumentSymbol[] | null };

  const outline = (symbol: DocumentSymbol): Outline => ({
    children: (symbol.children ?? []).map(outline),
    from: offset(doc, symbol.selectionRange.start),
    kind: kinds[symbol.kind - 1] ?? 'symbol',
    name: symbol.name,
    to: offset(doc, symbol.selectionRange.end),
  });

  return (result ?? []).map(outline);
};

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

  let workspace: Workspace | undefined;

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
    workspace: (client) => {
      workspace = new Files(client, display);
      return workspace;
    },
  }).connect(
    transport({
      handle: (message) => {
        const replies = server.handle(message);

        const updates = published(server, replies);

        queueMicrotask(() => {
          for (const { document, uri } of updates) {
            const doc = workspace?.getFile(uri)?.doc;

            publish(uri, {
              ...document,
              diagnostics: document.diagnostics.map((diagnostic) => ({
                ...diagnostic,
                fixes: doc ? fixes(server, uri, doc, diagnostic) : [],
              })),
              symbols: doc ? symbols(server, uri, doc) : [],
            });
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
