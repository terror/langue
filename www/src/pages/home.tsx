import { Code } from '@/components/code';
import { CopyButton } from '@/components/copy-button';
import { Header } from '@/components/header';
import { examples } from '@/lib/examples';
import type { ReactNode } from 'react';
import { Link } from 'react-router';

const headline = 'Languages from a single grammar.';

const install = 'cargo install langue';

const subline =
  'Write one grammar. langue derives the parser, formatter, language server and editor support.';

const input = '{"a": [1, true]}';

const tree =
  'ROOT@0..16\n  Object@0..16\n    \'{\'@0..1 "{"\n    MemberList@1..15\n      Member@1..15\n        string@1..4 "\\"a\\""\n        \':\'@4..5 ":"\n        whitespace@5..6 " "\n        Array@6..15\n          \'[\'@6..7 "["\n          ElementList@7..14\n            Number@7..8\n              number@7..8 "1"\n            \',\'@8..9 ","\n            whitespace@9..10 " "\n            True@10..14\n              \'true\'@10..14 "true"\n          \']\'@14..15 "]"\n    \'}\'@15..16 "}"';

const PlaygroundButton = () => (
  <Link
    className='bg-accent text-on-accent hover:bg-accent-hover focus-visible:outline-accent inline-flex h-11 items-center gap-2 rounded-lg px-5 text-[15px] font-medium focus-visible:outline-2 focus-visible:outline-offset-2'
    to='/playground'
  >
    Open the playground <span aria-hidden>→</span>
  </Link>
);

const InstallChip = () => (
  <div className='bg-surface flex h-11 max-w-full min-w-0 items-center gap-3 rounded-lg pr-1.5 pl-4 font-mono text-sm'>
    <span className='min-w-0 truncate'>
      <span className='text-text-3 select-none'>$ </span>
      {install}
    </span>
    <CopyButton text={install} />
  </div>
);

const Panel = ({
  caption,
  children,
  className = '',
}: {
  caption: string;
  children: ReactNode;
  className?: string;
}) => (
  <div
    className={`border-border min-w-0 overflow-hidden rounded-xl border ${className}`}
  >
    <div className='border-border text-text-3 flex h-10 items-center border-b px-5 font-mono text-xs'>
      {caption}
    </div>
    {children}
  </div>
);

const TreeOutput = () => (
  <pre className='overflow-x-auto p-5 font-mono text-[13px] leading-[1.7]'>
    {tree.split('\n').map((line, index) => {
      const [, indent, kind, range, text] =
        /^(\s*)(.+?)@(\d+\.\.\d+)(?: (.*))?$/.exec(line) ?? [];

      return (
        <div key={index}>
          {indent}
          <span>{kind}</span>
          <span className='text-text-3'>@{range}</span>
          {text && <span className='text-accent'> {text}</span>}
        </div>
      );
    })}
  </pre>
);

export const HomePage = () => (
  <div className='bg-bg text-text min-h-dvh text-base'>
    <Header />
    <main className='mx-auto max-w-[1120px] px-[clamp(20px,3vw,32px)]'>
      <section className='pt-[clamp(64px,8vw,112px)] pb-[clamp(48px,5vw,72px)]'>
        <h1 className='max-w-[980px] text-[clamp(34px,1.2rem+2.8vw,48px)] leading-[1.1] font-semibold tracking-[-0.03em] text-balance'>
          {headline}
        </h1>
        <p className='text-text-2 mt-6 max-w-[620px] text-lg leading-[1.6]'>
          {subline}
        </p>
        <div className='mt-10 flex flex-wrap items-center gap-3'>
          <PlaygroundButton />
          <InstallChip />
        </div>
      </section>

      <section className='flex flex-wrap gap-6 pb-[clamp(72px,8vw,112px)]'>
        <Panel caption='json.langue' className='flex-[999_1_560px]'>
          <Code text={examples[0].grammar} />
        </Panel>
        <Panel caption='langue parse json.langue' className='flex-[1_1_340px]'>
          <div className='bg-surface border-border border-b px-5 py-3 font-mono text-[13px]'>
            {input}
          </div>
          <TreeOutput />
        </Panel>
      </section>
    </main>
    <footer>
      <div className='text-text-3 mx-auto flex max-w-[1120px] flex-wrap items-center justify-between gap-4 px-[clamp(20px,3vw,32px)] py-8 text-[13px]'>
        <span>langue is dedicated to the public domain under CC0.</span>
        <nav className='flex gap-6'>
          <Link className='hover:text-text' to='/docs'>
            Documentation
          </Link>
          <Link className='hover:text-text' to='/playground'>
            Playground
          </Link>
          <a
            className='hover:text-text'
            href='https://github.com/terror/langue'
          >
            GitHub
          </a>
        </nav>
      </div>
    </footer>
  </div>
);
