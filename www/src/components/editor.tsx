import type { Fix } from '@/lib/lsp';
import { segments } from '@/lib/message';
import type { Diagnostic, Highlight } from '@/lib/types';
import {
  defaultKeymap,
  history,
  historyKeymap,
  indentWithTab,
} from '@codemirror/commands';
import { setDiagnostics } from '@codemirror/lint';
import {
  Annotation,
  Compartment,
  EditorState,
  type Extension,
  StateEffect,
  StateField,
} from '@codemirror/state';
import {
  Decoration,
  type DecorationSet,
  EditorView,
  drawSelection,
  keymap,
  lineNumbers,
} from '@codemirror/view';
import { type Ref, useEffect, useImperativeHandle, useRef } from 'react';

export type EditorHandle = {
  select: (from: number, to: number) => void;
};

type Range = {
  from: number;
  to: number;
};

type Props = {
  diagnostics?: (Diagnostic & { fixes?: Fix[] })[];
  highlights?: Highlight[];
  label: string;
  lsp?: Extension;
  mark?: Range;
  onChange?: (value: string) => void;
  onFormat?: () => void;
  ref?: Ref<EditorHandle>;
  value: string;
};

const external = Annotation.define<boolean>();

const decorations = () => {
  const effect = StateEffect.define<DecorationSet>();

  const field = StateField.define<DecorationSet>({
    create: () => Decoration.none,
    provide: (field) => EditorView.decorations.from(field),
    update: (value, transaction) => {
      for (const e of transaction.effects) {
        if (e.is(effect)) {
          return e.value;
        }
      }

      return value.map(transaction.changes);
    },
  });

  return { effect, field };
};

const highlighting = decorations();

const marking = decorations();

const inBounds = (range: Range, length: number) =>
  range.from <= range.to && range.to <= length;

const message = (diagnostic: Diagnostic, view: EditorView) => {
  const container = document.createElement('div');

  for (const segment of segments(diagnostic.message)) {
    const element = document.createElement(segment.code ? 'code' : 'span');
    element.textContent = segment.text;
    container.append(element);
  }

  const line = view.state.doc.lineAt(diagnostic.from);

  const location = document.createElement('div');
  location.className = 'cm-diagnosticLocation';
  location.textContent = `${line.number}:${diagnostic.from - line.from + 1}`;
  container.append(location);

  return container;
};

const theme = EditorView.theme({
  '&': {
    backgroundColor: 'var(--bg)',
    color: 'var(--text)',
    fontSize: '13px',
    height: '100%',
  },
  '&.cm-focused': { outline: 'none' },
  '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionLayer .cm-selectionBackground':
    {
      backgroundColor: 'var(--tint) !important',
    },
  '.cm-content ::selection': {
    backgroundColor: 'var(--tint) !important',
  },
  '.cm-content': { caretColor: 'var(--text)', padding: '8px 0' },
  '.cm-cursor': { borderLeftColor: 'var(--text)' },
  '.cm-diagnostic': {
    borderLeft: 'none',
    padding: '0',
  },
  '.cm-button': {
    backgroundColor: 'var(--surface)',
    backgroundImage: 'none',
    border: '1px solid var(--border)',
    borderRadius: '4px',
    color: 'var(--text)',
    fontFamily: 'var(--sans)',
    fontSize: '12px',
    padding: '2px 8px',
  },
  '.cm-dialog-close': {
    color: 'var(--text-3)',
    cursor: 'pointer',
  },
  '.cm-diagnosticAction': {
    backgroundColor: 'var(--surface)',
    border: '1px solid var(--border)',
    borderRadius: '4px',
    color: 'var(--text)',
    cursor: 'pointer',
    display: 'block',
    fontFamily: 'var(--sans)',
    fontSize: '12px',
    marginLeft: '0',
    marginTop: '8px',
    padding: '2px 8px',
  },
  '.cm-diagnosticAction:hover': { borderColor: 'var(--text-3)' },
  '.cm-diagnosticLocation': {
    color: 'var(--text-3)',
    fontFamily: 'var(--mono)',
    fontSize: '12px',
    marginTop: '4px',
  },
  '.cm-diagnostic code': { fontFamily: 'var(--mono)' },
  '.cm-gutters': {
    backgroundColor: 'var(--bg)',
    border: 'none',
    color: 'var(--gutter)',
  },
  '.cm-line': { padding: '0 16px 0 16px' },
  '.cm-foldGutter .cm-gutterElement': {
    cursor: 'pointer',
    padding: '0 4px',
  },
  '.cm-foldPlaceholder': {
    backgroundColor: 'var(--surface)',
    border: '1px solid var(--border)',
    borderRadius: '4px',
    color: 'var(--text-3)',
    margin: '0 2px',
    padding: '0 4px',
  },
  '.cm-lineNumbers .cm-gutterElement': {
    minWidth: '44px',
    padding: '0',
  },
  '.cm-lintRange-error': {
    backgroundImage: 'none',
    textDecoration: 'underline wavy var(--error)',
    textDecorationSkipInk: 'none',
    textUnderlineOffset: '4px',
  },
  '.cm-lintRange-warning': {
    backgroundImage: 'none',
    textDecoration: 'underline wavy var(--warning)',
    textDecorationSkipInk: 'none',
    textUnderlineOffset: '4px',
  },
  '.cm-lsp-reference-panel': {
    fontFamily: 'var(--mono)',
    fontSize: '12px',
    maxHeight: '160px',
    padding: '4px 0',
  },
  '.cm-lsp-reference-panel .cm-lsp-reference': { padding: '0 16px' },
  '.cm-lsp-reference-panel .cm-lsp-reference[aria-selected]': {
    backgroundColor: 'var(--tint)',
  },
  '.cm-lsp-reference-panel .cm-lsp-reference-file': {
    color: 'var(--text-3)',
    fontFamily: 'var(--sans)',
    fontWeight: '500',
    padding: '2px 16px',
  },
  '.cm-lsp-reference-panel:focus': { outline: 'none' },
  '.cm-mark': { backgroundColor: 'var(--tint)' },
  '.cm-panel.cm-lsp-message': {
    fontFamily: 'var(--sans)',
    fontSize: '12px',
    padding: '6px 16px',
  },
  '.cm-panel.cm-lsp-rename-panel': {
    fontFamily: 'var(--sans)',
    fontSize: '12px',
    padding: '6px 16px',
  },
  '.cm-panels': {
    backgroundColor: 'var(--bg)',
    color: 'var(--text)',
  },
  '.cm-panels-bottom': { borderTop: '1px solid var(--border)' },
  '.cm-panels-top': { borderBottom: '1px solid var(--border)' },
  '.cm-scroller': { fontFamily: 'var(--mono)', lineHeight: '20px' },
  '.cm-textfield': {
    backgroundColor: 'var(--bg)',
    border: '1px solid var(--border)',
    borderRadius: '4px',
    color: 'var(--text)',
    fontFamily: 'var(--mono)',
    fontSize: '12px',
    margin: '0 4px',
    outline: 'none',
    padding: '2px 6px',
  },
  '.cm-lsp-link:hover': {
    textDecoration: 'underline',
    textDecorationColor: 'var(--text-3)',
  },
  '.cm-lsp-occurrence': {
    backgroundColor: 'color-mix(in srgb, var(--accent) 16%, transparent)',
    borderRadius: '2px',
  },
  '.cm-tooltip .cm-code-actions': {
    fontFamily: 'var(--sans)',
    fontSize: '12px',
    listStyle: 'none',
    margin: '-4px -8px',
    padding: '0',
  },
  '.cm-tooltip .cm-code-actions li': {
    borderRadius: '4px',
    cursor: 'pointer',
    padding: '2px 8px',
  },
  '.cm-tooltip .cm-code-actions li[aria-selected=true]': {
    backgroundColor: 'var(--tint)',
  },
  '.cm-tooltip .cm-code-actions .cm-code-actions-empty': {
    color: 'var(--text-3)',
    cursor: 'default',
  },
  '.cm-tooltip': {
    backgroundColor: 'var(--bg)',
    border: '1px solid var(--border)',
    borderRadius: '6px',
    boxShadow: '0 8px 24px var(--shadow)',
    fontFamily: 'var(--sans)',
    fontSize: '13px',
    maxWidth: '420px',
    padding: '8px 12px',
  },
});

export const Editor = ({
  diagnostics = [],
  highlights = [],
  label,
  lsp = [],
  mark,
  onChange,
  onFormat,
  ref,
  value,
}: Props) => {
  const parent = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView>(null);
  const callbacks = useRef({ onChange, onFormat });
  const server = useRef(new Compartment());
  const initialLsp = useRef(lsp);

  useEffect(() => {
    callbacks.current = { onChange, onFormat };
  });

  useEffect(() => {
    const editor = new EditorView({
      parent: parent.current ?? undefined,
      state: EditorState.create({
        extensions: [
          lineNumbers(),
          history(),
          drawSelection(),
          EditorState.tabSize.of(2),
          EditorView.contentAttributes.of({ 'aria-label': label }),
          keymap.of([
            {
              key: 'Shift-Alt-f',
              run: () => {
                callbacks.current.onFormat?.();
                return true;
              },
            },
            indentWithTab,
            ...defaultKeymap,
            ...historyKeymap,
          ]),
          highlighting.field,
          marking.field,
          server.current.of(initialLsp.current),
          EditorView.updateListener.of((update) => {
            const changed =
              update.docChanged &&
              !update.transactions.some((transaction) =>
                transaction.annotation(external)
              );

            if (changed) {
              callbacks.current.onChange?.(update.state.doc.toString());
            }
          }),
          theme,
        ],
      }),
    });

    view.current = editor;

    return () => editor.destroy();
  }, [label]);

  useEffect(() => {
    view.current?.dispatch({
      effects: server.current.reconfigure(lsp),
    });
  }, [lsp]);

  useEffect(() => {
    const editor = view.current;

    if (!editor || editor.state.doc.toString() === value) {
      return;
    }

    editor.dispatch({
      annotations: external.of(true),
      changes: { from: 0, insert: value, to: editor.state.doc.length },
    });
  }, [value]);

  useEffect(() => {
    const editor = view.current;

    if (!editor) {
      return;
    }

    const length = editor.state.doc.length;

    const ranges = highlights
      .filter((highlight) => highlight.from < highlight.to)
      .filter((highlight) => inBounds(highlight, length))
      .map((highlight) =>
        Decoration.mark({ class: `hl-${highlight.name}` }).range(
          highlight.from,
          highlight.to
        )
      );

    editor.dispatch({
      effects: highlighting.effect.of(Decoration.set(ranges, true)),
    });
  }, [highlights, value]);

  useEffect(() => {
    const editor = view.current;

    if (!editor) {
      return;
    }

    const length = editor.state.doc.length;

    const ranges =
      mark && mark.from < mark.to && inBounds(mark, length)
        ? [Decoration.mark({ class: 'cm-mark' }).range(mark.from, mark.to)]
        : [];

    editor.dispatch({ effects: marking.effect.of(Decoration.set(ranges)) });
  }, [mark, value]);

  useEffect(() => {
    const editor = view.current;

    if (!editor) {
      return;
    }

    const length = editor.state.doc.length;

    editor.dispatch(
      setDiagnostics(
        editor.state,
        diagnostics
          .filter((diagnostic) => inBounds(diagnostic, length))
          .map((diagnostic) => ({
            actions: (diagnostic.fixes ?? []).map((fix) => ({
              apply: (view: EditorView) => {
                if (view.state.doc.eq(fix.doc)) {
                  view.dispatch({ changes: fix.changes, userEvent: 'input' });
                }
              },
              name: fix.title,
            })),
            from: diagnostic.from,
            message: diagnostic.message,
            renderMessage: (view: EditorView) => message(diagnostic, view),
            severity: diagnostic.severity,
            to: diagnostic.to,
          }))
      )
    );
  }, [diagnostics, value]);

  useImperativeHandle(
    ref,
    () => ({
      select: (from, to) => {
        const editor = view.current;

        if (!editor) {
          return;
        }

        editor.dispatch({
          scrollIntoView: true,
          selection: { anchor: from, head: to },
        });

        editor.focus();
      },
    }),
    []
  );

  return <div className='h-full min-h-0 overflow-hidden' ref={parent} />;
};
