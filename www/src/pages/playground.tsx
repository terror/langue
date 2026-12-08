import { Artifacts } from '@/components/artifacts';
import { Diagnostics } from '@/components/diagnostics';
import { Editor, type EditorHandle } from '@/components/editor';
import { ExamplesMenu } from '@/components/examples-menu';
import { FileTabs } from '@/components/file-tabs';
import { Logo } from '@/components/logo';
import { OutlineView } from '@/components/outline-view';
import { Pane, PaneAction } from '@/components/pane';
import { Panes } from '@/components/panes';
import { Stale } from '@/components/stale';
import { Tabs } from '@/components/tabs';
import { TreeView } from '@/components/tree-view';
import { type Example, examples } from '@/lib/examples';
import { type File, equal, renamable, untitled, uri } from '@/lib/files';
import { Session, highlighter, ready } from '@/lib/langue';
import { type Connection, type Report, connect } from '@/lib/lsp';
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
import { Link, useLocation } from 'react-router';

const tabs: { label: string; value: Tab }[] = [
  { label: 'Tree', value: 'tree' },
  { label: 'Outline', value: 'outline' },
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
        files: examples[0].files,
        grammars: examples[0].grammars,
        tab: 'tree',
      }
  );

  visits.set(visit, state);

  return state;
};

type Entry = File & { id: number };

let next = 0;

const identify = (files: File[]): Entry[] =>
  files.map((file) => ({ ...file, id: next++ }));

const strip = (entries: Entry[]): File[] =>
  entries.map(({ name, text }) => ({ name, text }));

type Published = {
  connection?: Connection;
  documents: Record<string, Report>;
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
    active: activeGrammar,
    add: addGrammar,
    change: changeGrammar,
    close: closeGrammar,
    count: grammarCount,
    diagnostics: grammarDiagnostics,
    grammar,
    grammars,
    load: loadGrammar,
    names: grammarNames,
    rename: renameGrammar,
    select: selectGrammar,
    stale,
    valid: validGrammar,
  } = useGrammar(session, start.grammars);

  const [files, setFiles] = useState(() => identify(start.files));
  const [active, setActive] = useState(() => uri(start.files[0].name));
  const [tab, setTab] = useState(start.tab);
  const [pane, setPane] = useState<PaneName>('input');
  const [selected, setSelected] = useState<string>();
  const [published, setPublished] = useState<Published>({ documents: {} });

  const current = files.find((file) => uri(file.name) === active) ?? files[0];

  const input = current.text;

  const lsp = useMemo(() => {
    if (validGrammar === undefined) {
      return undefined;
    }

    const connection = connect(validGrammar, {
      display: (target) => {
        setActive(target);
        setSelected(undefined);

        return new Promise((resolve) => requestAnimationFrame(() => resolve()));
      },
      publish: (target, document) =>
        setPublished((previous) => ({
          connection,
          documents: {
            ...(previous.connection === connection ? previous.documents : {}),
            [target]: document,
          },
        })),
    });

    return connection;
  }, [validGrammar]);

  useEffect(() => {
    lsp?.sync();
  }, [lsp, files]);

  const grammarEditor = useRef<EditorHandle>(null);
  const inputEditor = useRef<EditorHandle>(null);

  const narrow = useMediaQuery('(max-width: 767px)');

  useEffect(() => {
    localStorage.setItem(
      key,
      serialize({ files: strip(files), grammars, tab })
    );
  }, [grammars, files, tab]);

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
      tab === 'tree' || tab === 'outline' || validGrammar === undefined
        ? undefined
        : Session.generate(validGrammar, tab),
    [tab, validGrammar]
  );

  const documentFor = (name: string) =>
    published.connection === lsp ? published.documents[uri(name)] : undefined;

  const diagnosticsFor = (name: string) =>
    documentFor(name)?.diagnostics ??
    (name === current.name ? analysis?.diagnostics : []);

  const highlightsFor = (name: string) =>
    documentFor(name)?.highlights ??
    (name === current.name ? analysis?.highlights : []);

  const inputDiagnostics = diagnosticsFor(current.name) ?? [];

  const changeFile = (id: number, text: string) =>
    setFiles((previous) =>
      previous.map((file) => (file.id === id ? { ...file, text } : file))
    );

  const setInput = (text: string) => changeFile(current.id, text);

  const selectFile = (name: string) => {
    setActive(uri(name));
    setSelected(undefined);
  };

  const addFile = () => {
    const name = untitled(
      files.map((file) => file.name),
      current.name
    );

    setFiles([...files, ...identify([{ name, text: '' }])]);
    selectFile(name);
  };

  const closeFile = (index: number) => {
    const remaining = files.filter((_, other) => other !== index);

    setFiles(remaining);

    if (files[index] === current) {
      selectFile(remaining[Math.max(index - 1, 0)].name);
    }
  };

  const renameFile = (index: number, name: string) => {
    const others = files
      .filter((_, other) => other !== index)
      .map((file) => file.name);

    if (!renamable(others, name)) {
      return;
    }

    setFiles(
      files.map((file, other) => (other === index ? { ...file, name } : file))
    );

    if (files[index] === current) {
      setActive(uri(name));
    }
  };

  const loadExample = (example: Example) => {
    loadGrammar(example.grammars);
    setFiles(identify(example.files));
    selectFile(example.files[0].name);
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

  const selectRootDiagnostic = (diagnostic: Diagnostic) => {
    selectGrammar(0);

    requestAnimationFrame(() =>
      grammarEditor.current?.select(diagnostic.from, diagnostic.to)
    );
  };

  const selectedNode =
    analysis && selected !== undefined
      ? find(analysis.tree, input, selected)
      : undefined;

  const currentExample = examples.find((example) =>
    equal(example.grammars, grammars)
  )?.name;

  const copyOutput = () =>
    navigator.clipboard.writeText(
      (generated?.artifacts ?? [])
        .map((artifact) => artifact.contents)
        .join('\n')
    );

  const counts: Record<PaneName, number> = {
    grammar: grammarCount,
    input: inputDiagnostics.length,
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
      label={
        <FileTabs
          active={activeGrammar}
          names={grammarNames}
          onAdd={addGrammar}
          onClose={closeGrammar}
          onRename={renameGrammar}
          onSelect={selectGrammar}
        />
      }
    >
      <Editor
        diagnostics={grammarDiagnostics}
        highlights={grammarHighlights}
        key={activeGrammar}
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
          diagnostics={inputDiagnostics}
          onSelect={selectInputDiagnostic}
          text={input}
        />
      }
      label={
        <FileTabs
          active={files.indexOf(current)}
          names={files.map((file) => file.name)}
          onAdd={addFile}
          onClose={closeFile}
          onRename={renameFile}
          onSelect={(index) => selectFile(files[index].name)}
        />
      }
    >
      {files.map((file) => (
        <div
          className={file.id === current.id ? 'h-full' : 'hidden'}
          key={file.id}
        >
          <Editor
            diagnostics={diagnosticsFor(file.name)}
            highlights={highlightsFor(file.name)}
            label='Input'
            lsp={lsp?.plugin(uri(file.name))}
            mark={file.id === current.id ? selectedNode : undefined}
            onChange={(text) => changeFile(file.id, text)}
            onFormat={formatInput}
            ref={file.id === current.id ? inputEditor : undefined}
            value={file.text}
          />
        </div>
      ))}
    </Pane>
  );

  const outputPane = (
    <Pane
      footer={
        generated && (
          <Diagnostics
            diagnostics={generated.diagnostics}
            onSelect={selectRootDiagnostic}
            text={validGrammar?.[0].text ?? ''}
          />
        )
      }
      action={
        tab === 'tree' || tab === 'outline' ? undefined : (
          <PaneAction onClick={copyOutput}>Copy</PaneAction>
        )
      }
      label={<Tabs onSelect={setTab} selected={tab} tabs={tabs} />}
    >
      <Stale stale={stale}>
        {tab === 'tree' ? (
          analysis && (
            <TreeView
              input={input}
              onSelect={setSelected}
              selected={selected}
              tree={analysis.tree}
            />
          )
        ) : tab === 'outline' ? (
          <OutlineView
            onSelect={(symbol) =>
              inputEditor.current?.select(symbol.from, symbol.to)
            }
            symbols={documentFor(current.name)?.symbols ?? []}
          />
        ) : (
          generated && <Artifacts artifacts={generated.artifacts} />
        )}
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
        <ShareButton state={{ files: strip(files), grammars, tab }} />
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
        <Panes
          grammar={grammarPane}
          id='playground'
          input={inputPane}
          output={outputPane}
        />
      )}
    </div>
  );
};
