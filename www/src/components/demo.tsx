import { Artifacts } from '@/components/artifacts';
import { Spans } from '@/components/code';
import { Diagnostics } from '@/components/diagnostics';
import { Editor, type EditorHandle } from '@/components/editor';
import { ExamplesMenu } from '@/components/examples-menu';
import { Pane } from '@/components/pane';
import { Panes } from '@/components/panes';
import { Stale } from '@/components/stale';
import { Tabs } from '@/components/tabs';
import { TreeView } from '@/components/tree-view';
import { type Output, outputs, playgroundTab } from '@/lib/demo';
import { type Example, examples } from '@/lib/examples';
import { equal } from '@/lib/files';
import { Session, highlighter } from '@/lib/langue';
import { encode } from '@/lib/share';
import { find } from '@/lib/tree';
import { useGrammar } from '@/lib/use-grammar';
import { useLsp } from '@/lib/use-lsp';
import { useMediaQuery } from '@/lib/use-media-query';
import { use, useMemo, useRef, useState } from 'react';
import { useNavigate } from 'react-router';

export const Demo = () => {
  const meta = use(highlighter);

  const navigate = useNavigate();

  const narrow = useMediaQuery('(max-width: 767px)');

  const [session] = useState(() => new Session());

  const {
    change: changeGrammar,
    load: loadGrammar,
    diagnostics: grammarDiagnostics,
    grammar,
    grammars,
    stale,
    valid,
  } = useGrammar(session, examples[0].grammars);

  const inputLsp = useLsp(valid);

  const [input, setInput] = useState(examples[0].input);
  const [output, setOutput] = useState<Output>('tree');
  const [selected, setSelected] = useState<string>();

  const grammarEditor = useRef<EditorHandle>(null);
  const inputEditor = useRef<EditorHandle>(null);

  const grammarHighlights = useMemo(
    () => meta.analyze(grammar)?.highlights ?? [],
    [meta, grammar]
  );

  const analysis = useMemo(
    () => (valid === undefined ? undefined : session.analyze(input)),
    [session, valid, input]
  );

  const formatted = useMemo(() => {
    if (output !== 'formatted' || valid === undefined) {
      return undefined;
    }

    const text = session.format(input);

    if (text === undefined) {
      return undefined;
    }

    return { highlights: session.analyze(text)?.highlights ?? [], text };
  }, [session, output, valid, input]);

  const generated = useMemo(
    () =>
      output === 'tree' || output === 'formatted' || valid === undefined
        ? undefined
        : Session.generate(valid, output),
    [output, valid]
  );

  const selectedNode =
    analysis && selected !== undefined
      ? find(analysis.tree, input, selected)
      : undefined;

  const current = examples.find((example) =>
    equal(example.grammars, grammars)
  )?.name;

  const loadExample = (example: Example) => {
    loadGrammar(example.grammars);
    setInput(example.input);
    setSelected(undefined);
  };

  const openPlayground = async () => {
    const hash = await encode({
      files: [{ name: 'input', text: input }],
      grammars,
      tab: playgroundTab(output),
    });

    navigate({ hash, pathname: '/playground' });
  };

  const selectInGrammar = (from: number, to: number) =>
    grammarEditor.current?.select(from, to);

  const result = (() => {
    if (valid === undefined) {
      return (
        <p className='text-text-3 px-5 pt-2 text-xs'>
          Fix the errors in the grammar to see its output.
        </p>
      );
    }

    switch (output) {
      case 'tree':
        return (
          analysis && (
            <TreeView
              input={input}
              onSelect={setSelected}
              selected={selected}
              tree={analysis.tree}
            />
          )
        );
      case 'formatted':
        return formatted ? (
          <div className='h-full overflow-auto'>
            <Spans highlights={formatted.highlights} text={formatted.text} />
          </div>
        ) : (
          <p className='text-text-3 px-5 pt-2 text-xs'>
            Fix the errors in the input to format it.
          </p>
        );
      default:
        return generated && <Artifacts artifacts={generated.artifacts} />;
    }
  })();

  return (
    <div className='border-border flex h-full flex-col overflow-hidden rounded-xl border text-[13px]'>
      <div className='flex h-12 shrink-0 items-center gap-3 pr-4 pl-3'>
        <ExamplesMenu
          current={current}
          examples={examples}
          onSelect={loadExample}
        />
        <div className='flex-1' />
        <button
          className='text-text-2 hover:text-text shrink-0 font-medium'
          onClick={openPlayground}
          type='button'
        >
          <span className='max-sm:hidden'>Open in playground</span>
          <span className='sm:hidden'>Playground</span>{' '}
          <span aria-hidden>→</span>
        </button>
      </div>
      <div className='border-border flex min-h-0 flex-1 flex-col border-t'>
        <Panes
          grammar={
            <Pane
              footer={
                <Diagnostics
                  diagnostics={grammarDiagnostics}
                  onSelect={(diagnostic) =>
                    selectInGrammar(diagnostic.from, diagnostic.to)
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
                ref={grammarEditor}
                value={grammar}
              />
            </Pane>
          }
          id='demo'
          input={
            <Pane
              footer={
                <Diagnostics
                  diagnostics={analysis?.diagnostics ?? []}
                  onSelect={(diagnostic) =>
                    inputEditor.current?.select(diagnostic.from, diagnostic.to)
                  }
                  text={input}
                />
              }
              label='Input'
            >
              <Editor
                diagnostics={analysis?.diagnostics}
                highlights={analysis?.highlights}
                label='Input'
                lsp={inputLsp?.plugin('file:///input')}
                mark={selectedNode}
                onChange={setInput}
                ref={inputEditor}
                value={input}
              />
            </Pane>
          }
          output={
            <Pane
              footer={
                generated && (
                  <Diagnostics
                    diagnostics={generated.diagnostics}
                    onSelect={(diagnostic) =>
                      selectInGrammar(diagnostic.from, diagnostic.to)
                    }
                    text={valid?.[0].text ?? ''}
                  />
                )
              }
              label={
                <div className='[scrollbar-width:none] overflow-x-auto'>
                  <Tabs onSelect={setOutput} selected={output} tabs={outputs} />
                </div>
              }
            >
              <Stale stale={stale}>{result}</Stale>
            </Pane>
          }
          stacked={narrow}
        />
      </div>
    </div>
  );
};
