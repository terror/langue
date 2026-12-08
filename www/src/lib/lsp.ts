import { foldGutter, foldKeymap, foldService } from '@codemirror/language';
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
import {
  type Extension,
  Prec,
  StateEffect,
  StateField,
  type Text,
} from '@codemirror/state';
import {
  Decoration,
  type DecorationSet,
  EditorView,
  type Tooltip,
  ViewPlugin,
  type ViewUpdate,
  keymap,
  showTooltip,
} from '@codemirror/view';

import type { File } from './files';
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

export type Edit = {
  changes: { from: number; insert: string; to: number }[];
  uri: string;
};

type Item = { edits: Edit[]; title: string };

type Menu = { items: Item[]; pos: number; selected: number };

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

export const edits = (
  action: CodeAction,
  doc: (uri: string) => Text | undefined
): Edit[] | undefined => {
  const changes = Object.entries(action.edit?.changes ?? {});

  const resolved = changes.flatMap(([uri, edits]) => {
    const text = doc(uri);

    if (!text) {
      return [];
    }

    return [
      {
        changes: edits.map((edit) => ({
          from: offset(text, edit.range.start),
          insert: edit.newText,
          to: offset(text, edit.range.end),
        })),
        uri,
      },
    ];
  });

  return resolved.length === 0 || resolved.length !== changes.length
    ? undefined
    : resolved;
};

const setMenu = StateEffect.define<Menu | null>();

const apply = (view: EditorView, item: Item) => {
  const plugin = LSPPlugin.get(view);

  view.dispatch({ effects: setMenu.of(null) });

  for (const { changes, uri } of item.edits) {
    plugin?.client.workspace.updateFile(uri, { changes, userEvent: 'input' });
  }
};

const tooltip = (menu: Menu): Tooltip => ({
  create: (view) => {
    const dom = document.createElement('ul');
    dom.className = 'cm-code-actions';
    dom.setAttribute('aria-label', 'Code actions');
    dom.setAttribute('role', 'listbox');

    if (menu.items.length === 0) {
      const empty = document.createElement('li');
      empty.className = 'cm-code-actions-empty';
      empty.textContent = 'No code actions';
      dom.append(empty);
    }

    menu.items.forEach((item, index) => {
      const option = document.createElement('li');
      option.setAttribute('aria-selected', String(index === menu.selected));
      option.setAttribute('role', 'option');
      option.textContent = item.title;
      option.addEventListener('mousedown', (event) => {
        event.preventDefault();
        apply(view, item);
      });
      dom.append(option);
    });

    return { dom };
  },
  pos: menu.pos,
});

const menuField = StateField.define<Menu | null>({
  create: () => null,
  provide: (field) =>
    showTooltip.from(field, (menu) => (menu ? tooltip(menu) : null)),
  update: (menu, transaction) => {
    for (const effect of transaction.effects) {
      if (effect.is(setMenu)) {
        return effect.value;
      }
    }

    return transaction.docChanged || transaction.selection ? null : menu;
  },
});

const openMenu = (view: EditorView) => {
  const plugin = LSPPlugin.get(view);

  if (!plugin) {
    return false;
  }

  const { from, to } = view.state.selection.main;

  const doc = view.state.doc;

  plugin.client.sync();

  plugin.client
    .request<unknown, CodeAction[] | null>('textDocument/codeAction', {
      context: { diagnostics: [] },
      range: { end: plugin.toPosition(to), start: plugin.toPosition(from) },
      textDocument: { uri: plugin.uri },
    })
    .then(
      (actions) => {
        if (view.state.doc !== doc) {
          return;
        }

        const items = (actions ?? []).flatMap((action) => {
          const resolved = edits(
            action,
            (uri) => plugin.client.workspace.getFile(uri)?.doc
          );

          return resolved ? [{ edits: resolved, title: action.title }] : [];
        });

        view.dispatch({
          effects: setMenu.of({ items, pos: from, selected: 0 }),
        });
      },
      (error) => plugin.reportError('Code action request failed', error)
    );

  return true;
};

const withMenu =
  (run: (view: EditorView, menu: Menu) => void) => (view: EditorView) => {
    const menu = view.state.field(menuField, false);

    if (!menu) {
      return false;
    }

    run(view, menu);

    return true;
  };

const move = (step: number) =>
  withMenu((view, menu) => {
    if (menu.items.length === 0) {
      return;
    }

    const selected =
      (menu.selected + step + menu.items.length) % menu.items.length;

    view.dispatch({ effects: setMenu.of({ ...menu, selected }) });
  });

export const codeActions: Extension = [
  menuField,
  Prec.high(
    keymap.of([
      { key: 'ArrowDown', run: move(1) },
      { key: 'ArrowUp', run: move(-1) },
      {
        key: 'Enter',
        run: withMenu((view, menu) => {
          const item = menu.items[menu.selected];

          if (item) {
            apply(view, item);
          } else {
            view.dispatch({ effects: setMenu.of(null) });
          }
        }),
      },
      {
        key: 'Escape',
        run: withMenu((view) => view.dispatch({ effects: setMenu.of(null) })),
      },
    ])
  ),
  keymap.of([{ key: 'Mod-.', preventDefault: true, run: openMenu }]),
];

export const occurrences = (
  doc: Text,
  highlights: { range: Range }[] | null
): DecorationSet =>
  Decoration.set(
    (highlights ?? []).map(({ range }) =>
      occurrence.range(offset(doc, range.start), offset(doc, range.end))
    ),
    true
  );

const occurrence = Decoration.mark({ class: 'cm-lsp-occurrence' });

const setOccurrences = StateEffect.define<DecorationSet>();

const occurrenceField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  provide: (field) => EditorView.decorations.from(field),
  update: (decorations, transaction) => {
    for (const effect of transaction.effects) {
      if (effect.is(setOccurrences)) {
        return effect.value;
      }
    }

    return transaction.docChanged ? Decoration.none : decorations;
  },
});

const requester = (
  relevant: (update: ViewUpdate) => boolean,
  request: (view: EditorView, plugin: LSPPlugin) => void
) =>
  ViewPlugin.fromClass(
    class {
      timeout: ReturnType<typeof setTimeout> | undefined;

      view: EditorView;

      constructor(view: EditorView) {
        this.view = view;
        this.schedule();
      }

      destroy() {
        clearTimeout(this.timeout);
      }

      schedule() {
        clearTimeout(this.timeout);

        this.timeout = setTimeout(() => {
          const plugin = LSPPlugin.get(this.view);

          if (plugin) {
            request(this.view, plugin);
          }
        }, 100);
      }

      update(update: ViewUpdate) {
        if (relevant(update)) {
          this.schedule();
        }
      }
    }
  );

const occurrencePlugin = requester(
  (update) => update.selectionSet || update.docChanged,
  (view, plugin) => {
    const doc = view.state.doc;

    const head = view.state.selection.main.head;

    plugin.client.sync();

    plugin.client
      .request<unknown, { range: Range }[] | null>(
        'textDocument/documentHighlight',
        {
          position: plugin.toPosition(head),
          textDocument: { uri: plugin.uri },
        }
      )
      .then(
        (highlights) => {
          if (
            view.state.doc !== doc ||
            view.state.selection.main.head !== head
          ) {
            return;
          }

          view.dispatch({
            effects: setOccurrences.of(occurrences(doc, highlights)),
          });
        },
        () => {}
      );
  }
);

type DocumentLink = { range: Range; target?: string };

const link = (target: string) =>
  Decoration.mark({
    attributes: { 'data-target': target },
    class: 'cm-lsp-link',
  });

export const links = (
  doc: Text,
  documentLinks: DocumentLink[] | null
): DecorationSet =>
  Decoration.set(
    (documentLinks ?? []).flatMap(({ range, target }) =>
      target
        ? [link(target).range(offset(doc, range.start), offset(doc, range.end))]
        : []
    ),
    true
  );

const setLinks = StateEffect.define<DecorationSet>();

const linkField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  provide: (field) => EditorView.decorations.from(field),
  update: (decorations, transaction) => {
    for (const effect of transaction.effects) {
      if (effect.is(setLinks)) {
        return effect.value;
      }
    }

    return decorations.map(transaction.changes);
  },
});

const linkPlugin = requester(
  (update) => update.docChanged,
  (view, plugin) => {
    const doc = view.state.doc;

    plugin.client.sync();

    plugin.client
      .request<unknown, DocumentLink[] | null>('textDocument/documentLink', {
        textDocument: { uri: plugin.uri },
      })
      .then(
        (documentLinks) => {
          if (view.state.doc === doc) {
            view.dispatch({ effects: setLinks.of(links(doc, documentLinks)) });
          }
        },
        () => {}
      );
  }
);

const linking: Extension = [
  linkField,
  linkPlugin,
  EditorView.domEventHandlers({
    mousedown: (event, view) => {
      if (
        !(event.metaKey || event.ctrlKey) ||
        !(event.target instanceof Element)
      ) {
        return false;
      }

      const target = event.target
        .closest('[data-target]')
        ?.getAttribute('data-target');

      if (!target) {
        return false;
      }

      event.preventDefault();

      void LSPPlugin.get(view)?.client.workspace.displayFile(target);

      return true;
    },
  }),
];

type Fold = { from: number; to: number };

type FoldingRange = { endLine: number; kind?: string; startLine: number };

export const folds = (doc: Text, ranges: FoldingRange[] | null): Fold[] =>
  (ranges ?? []).flatMap(({ endLine, kind, startLine }) => {
    if (startLine >= doc.lines || endLine >= doc.lines) {
      return [];
    }

    const start = doc.line(startLine + 1);

    const end = doc.line(endLine + 1);

    const content = end.text.trimStart();

    const to =
      kind !== 'comment' && /^[)\]}]/.test(content)
        ? end.from + end.text.length - content.length
        : end.to;

    return to > start.to ? [{ from: start.to, to }] : [];
  });

const setFolds = StateEffect.define<Fold[]>();

const foldField = StateField.define<Fold[]>({
  create: () => [],
  update: (current, transaction) => {
    for (const effect of transaction.effects) {
      if (effect.is(setFolds)) {
        return effect.value;
      }
    }

    if (!transaction.docChanged) {
      return current;
    }

    return current.map(({ from, to }) => ({
      from: transaction.changes.mapPos(from),
      to: transaction.changes.mapPos(to),
    }));
  },
});

const foldPlugin = requester(
  (update) => update.docChanged,
  (view, plugin) => {
    const doc = view.state.doc;

    plugin.client.sync();

    plugin.client
      .request<unknown, FoldingRange[] | null>('textDocument/foldingRange', {
        textDocument: { uri: plugin.uri },
      })
      .then(
        (ranges) => {
          if (view.state.doc === doc) {
            view.dispatch({ effects: setFolds.of(folds(doc, ranges)) });
          }
        },
        () => {}
      );
  }
);

const folding: Extension = [
  foldField,
  foldPlugin,
  foldService.of(
    (state, _, lineEnd) =>
      state.field(foldField, false)?.find((fold) => fold.from === lineEnd) ??
      null
  ),
  foldGutter({
    foldingChanged: (update) =>
      update.transactions.some((transaction) =>
        transaction.effects.some((effect) => effect.is(setFolds))
      ),
  }),
  keymap.of(foldKeymap),
];

type SelectionRange = { parent?: SelectionRange; range: Range };

export const expansion = (
  doc: Text,
  chain: SelectionRange | undefined,
  from: number,
  to: number
): { from: number; to: number } | undefined => {
  for (let current = chain; current; current = current.parent) {
    const start = offset(doc, current.range.start);

    const end = offset(doc, current.range.end);

    if (start <= from && to <= end && (start < from || to < end)) {
      return { from: start, to: end };
    }
  }

  return undefined;
};

const expand = (view: EditorView) => {
  const plugin = LSPPlugin.get(view);

  if (!plugin) {
    return false;
  }

  const doc = view.state.doc;

  const selection = view.state.selection.main;

  plugin.client.sync();

  plugin.client
    .request<unknown, SelectionRange[] | null>('textDocument/selectionRange', {
      positions: [plugin.toPosition(selection.from)],
      textDocument: { uri: plugin.uri },
    })
    .then(
      (ranges) => {
        if (
          view.state.doc !== doc ||
          !view.state.selection.main.eq(selection)
        ) {
          return;
        }

        const next = expansion(doc, ranges?.[0], selection.from, selection.to);

        if (next) {
          view.dispatch({ selection: { anchor: next.from, head: next.to } });
        }
      },
      (error) => plugin.reportError('Selection range request failed', error)
    );

  return true;
};

const ignore: Callbacks = {
  display: async () => {},
  publish: () => {},
};

export const connect = (
  grammars: File[],
  { display, publish }: Callbacks = ignore
): Connection | undefined => {
  let server: LanguageServer;

  let workspace: Workspace | undefined;

  try {
    server = new LanguageServer(grammars);
  } catch {
    return undefined;
  }

  const client = new LSPClient({
    extensions: [
      codeActions,
      occurrenceField,
      occurrencePlugin,
      folding,
      linking,
      Prec.high(
        keymap.of([{ key: 'Mod-i', preventDefault: true, run: expand }])
      ),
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
