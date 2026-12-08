import { Artifacts } from '@/components/artifacts';
import { Diagnostics } from '@/components/diagnostics';
import { Editor, type EditorHandle } from '@/components/editor';
import { ExamplesMenu } from '@/components/examples-menu';
import { Logo } from '@/components/logo';
import { Pane, PaneAction } from '@/components/pane';
import { Stale } from '@/components/stale';
import { Tabs } from '@/components/tabs';
import { TreeView } from '@/components/tree-view';
import { type Example, examples } from '@/lib/examples';
import { Session, highlighter, ready } from '@/lib/langue';
import {
  type State,
  type Tab,
  decode,
  deserialize,
  encode,
  serialize,
} from '@/lib/share';
import { find, nodeAt } from '@/lib/tree';
import type { Diagnostic } from '@/lib/types';
import { useCopied } from '@/lib/use-copied';
import { useGrammar } from '@/lib/use-grammar';
import { useMediaQuery } from '@/lib/use-media-query';
import { use, useEffect, useMemo, useRef, useState } from 'react';
import {
  Group,
  Panel,
  Separator,
  useDefaultLayout,
} from 'react-resizable-panels';
import { Link, useLocation } from 'react-router';

const tabs: { label: string; value: Tab }[] = [
  { label: 'Tree', value: 'tree' },
  { label: 'Rust', value: 'rust' },
  { label: 'Tree-sitter', value: 'tree-sitter' },
  { label: 'Lark', value: 'lark' },
  { label: 'GBNF', value: 'gbnf' },
];

const panes = ['grammar', 'input', 'output'] as const;

type PaneName = (typeof panes)[number];

const key = 'playground';

const stored = () => deserialize(localStorage.getItem(key) ?? '');

const visits = new Map<string, Promise<State>>();

const initial = (visit: string, hash: string) => {
  const cached = visits.get(visit);

  if (cached) {
    return cached;
  }

  const state = Promise.all([ready, decode(hash)]).then(
    ([, state]): State =>
      state ??
      stored() ?? {
        grammar: examples[0].grammar,
        input: examples[0].input,
        tab: 'tree',
      }
  );

  visits.set(visit, state);

  return state;
};

const ShareButton = ({ state }: { state: State }) => {
  const { copied, copy } = useCopied();

  const share = async () => {
    const hash = await encode(state);

    history.replaceState(null, '', `#${hash}`);

    await copy(location.href);
  };

  return (
    <button
      className='border-border hover:bg-surface h-7 min-w-[92px] rounded-md border px-2.5 text-[13px]'
      onClick={share}
      type='button'
    >
      {copied ? 'Link copied' : 'Share'}
    </button>
  );
};

export const PlaygroundPage = () => {
  const location = useLocation();

  const start = use(initial(location.key, location.hash.slice(1)));

  const meta = use(highlighter);

  const [session] = useState(() => new Session());

  const {
    change: changeGrammar,
    load: loadGrammar,
    diagnostics: grammarDiagnostics,
    grammar,
    stale,
    valid: validGrammar,
  } = useGrammar(session, start.grammar);

  const [input, setInput] = useState(start.input);
  const [tab, setTab] = useState(start.tab);
  const [pane, setPane] = useState<PaneName>('input');
  const [selected, setSelected] = useState<string>();

  const grammarEditor = useRef<EditorHandle>(null);
  const inputEditor = useRef<EditorHandle>(null);

  const narrow = useMediaQuery('(max-width: 767px)');

  const columns = useDefaultLayout({ id: 'columns', storage: localStorage });

  const rows = useDefaultLayout({ id: 'rows', storage: localStorage });

  useEffect(() => {
    localStorage.setItem(key, serialize({ grammar, input, tab }));
  }, [grammar, input, tab]);

  const grammarHighlights = useMemo(
    () => meta.analyze(grammar)?.highlights ?? [],
    [meta, grammar]
  );

  const analysis = useMemo(
    () => (validGrammar === undefined ? undefined : session.analyze(input)),
    [session, validGrammar, input]
  );

  const generated = useMemo(
    () =>
      tab === 'tree' || validGrammar === undefined
        ? undefined
        : Session.generate(validGrammar, tab),
    [tab, validGrammar]
  );

  const loadExample = (example: Example) => {
    loadGrammar(example.grammar);
    setInput(example.input);
    setSelected(undefined);
  };

  const formatGrammar = () => {
    const formatted = meta.format(grammar);

    if (formatted !== undefined) {
      changeGrammar(formatted);
    }
  };

  const formatInput = () => {
    const formatted = session.format(input);

    if (formatted !== undefined) {
      setInput(formatted);
    }
  };

  const selectInputDiagnostic = (diagnostic: Diagnostic) => {
    inputEditor.current?.select(diagnostic.from, diagnostic.to);

    if (analysis) {
      setSelected(nodeAt(analysis.tree, input, diagnostic.from));
    }
  };

  const selectedNode =
    analysis && selected !== undefined
      ? find(analysis.tree, input, selected)
      : undefined;

  const currentExample = examples.find(
    (example) => example.grammar === grammar
  )?.name;

  const copyOutput = () =>
    navigator.clipboard.writeText(
      (generated?.artifacts ?? [])
        .map((artifact) => artifact.contents)
        .join('\n')
    );

  const counts: Record<PaneName, number> = {
    grammar: grammarDiagnostics.length,
    input: analysis?.diagnostics.length ?? 0,
    output: 0,
  };

  const grammarPane = (
    <Pane
      action={<PaneAction onClick={formatGrammar}>Format</PaneAction>}
      footer={
        <Diagnostics
          diagnostics={grammarDiagnostics}
          onSelect={(diagnostic) =>
            grammarEditor.current?.select(diagnostic.from, diagnostic.to)
          }
          text={grammar}
        />
      }
      label='Grammar'
    >
      <Editor
        diagnostics={grammarDiagnostics}
        highlights={grammarHighlights}
        label='Grammar'
        onChange={changeGrammar}
        onFormat={formatGrammar}
        ref={grammarEditor}
        value={grammar}
      />
    </Pane>
  );

  const inputPane = (
    <Pane
      action={<PaneAction onClick={formatInput}>Format</PaneAction>}
      footer={
        <Diagnostics
          diagnostics={analysis?.diagnostics ?? []}
          onSelect={selectInputDiagnostic}
          text={input}
        />
      }
      label='Input'
    >
      <Editor
        diagnostics={analysis?.diagnostics}
        highlights={analysis?.highlights}
        label='Input'
        mark={selectedNode}
        onChange={setInput}
        onFormat={formatInput}
        ref={inputEditor}
        value={input}
      />
    </Pane>
  );

  const outputPane = (
    <Pane
      footer={
        generated && (
          <Diagnostics
            diagnostics={generated.diagnostics}
            onSelect={(diagnostic) =>
              grammarEditor.current?.select(diagnostic.from, diagnostic.to)
            }
            text={validGrammar ?? ''}
          />
        )
      }
      action={
        tab === 'tree' ? undefined : (
          <PaneAction onClick={copyOutput}>Copy</PaneAction>
        )
      }
      label={<Tabs onSelect={setTab} selected={tab} tabs={tabs} />}
    >
      <Stale stale={stale}>
        {tab === 'tree'
          ? analysis && (
              <TreeView
                input={input}
                onSelect={setSelected}
                selected={selected}
                tree={analysis.tree}
              />
            )
          : generated && <Artifacts artifacts={generated.artifacts} />}
      </Stale>
    </Pane>
  );

  const contents: Record<PaneName, typeof grammarPane> = {
    grammar: grammarPane,
    input: inputPane,
    output: outputPane,
  };

  return (
    <div className='bg-bg text-text flex h-dvh flex-col text-[13px]'>
      <header className='flex h-12 shrink-0 items-center gap-3 pr-3 pl-5 max-md:h-[52px]'>
        <Link
          className='flex items-center gap-1.5 text-[15px] font-semibold tracking-[-0.01em]'
          to='/'
        >
          <Logo className='h-3 w-auto' />
          langue
        </Link>
        <ExamplesMenu
          current={currentExample}
          examples={examples}
          onSelect={loadExample}
        />
        <div className='flex-1' />
        <ShareButton state={{ grammar, input, tab }} />
      </header>
      {narrow ? (
        <>
          <nav
            className='border-border flex h-11 shrink-0 border-b'
            role='tablist'
          >
            {panes.map((name) => (
              <button
                aria-selected={pane === name}
                className={`flex flex-1 items-center justify-center gap-1.5 border-b-[1.5px] text-[13px] font-medium capitalize ${
                  pane === name
                    ? 'border-text text-text'
                    : 'text-text-3 border-transparent'
                }`}
                key={name}
                onClick={() => setPane(name)}
                role='tab'
                type='button'
              >
                {name}
                {counts[name] > 0 && (
                  <span className='bg-error text-bg rounded-full px-1.5 text-[11px] leading-4 font-semibold'>
                    {counts[name]}
                  </span>
                )}
              </button>
            ))}
          </nav>
          <main className='min-h-0 flex-1'>{contents[pane]}</main>
        </>
      ) : (
        <Group
          className='min-h-0 flex-1'
          defaultLayout={columns.defaultLayout}
          onLayoutChanged={columns.onLayoutChanged}
          orientation='horizontal'
        >
          <Panel defaultSize='50' id='grammar' minSize='20'>
            {grammarPane}
          </Panel>
          <Separator className='bg-border hover:bg-accent data-[separator=active]:bg-accent w-px transition-colors' />
          <Panel defaultSize='50' id='right' minSize='20'>
            <Group
              className='h-full'
              defaultLayout={rows.defaultLayout}
              onLayoutChanged={rows.onLayoutChanged}
              orientation='vertical'
            >
              <Panel defaultSize='50' id='input' minSize='15'>
                {inputPane}
              </Panel>
              <Separator className='bg-border hover:bg-accent data-[separator=active]:bg-accent h-px transition-colors' />
              <Panel defaultSize='50' id='output' minSize='15'>
                {outputPane}
              </Panel>
            </Group>
          </Panel>
        </Group>
      )}
    </div>
  );
};
