import { Code } from '@/components/code';
import { CopyButton } from '@/components/copy-button';
import { Header } from '@/components/header';
import { examples } from '@/lib/examples';
import type { ReactNode } from 'react';
import { Link } from 'react-router';

const install = 'cargo install --git https://github.com/terror/langue langue';

const input = '{"a": [1, true]}';

const tree =
  'ROOT@0..16\n  Object@0..16\n    \'{\'@0..1 "{"\n    MemberList@1..15\n      Member@1..15\n        string@1..4 "\\"a\\""\n        \':\'@4..5 ":"\n        whitespace@5..6 " "\n        Array@6..15\n          \'[\'@6..7 "["\n          ElementList@7..14\n            Number@7..8\n              number@7..8 "1"\n            \',\'@8..9 ","\n            whitespace@9..10 " "\n            True@10..14\n              \'true\'@10..14 "true"\n          \']\'@14..15 "]"\n    \'}\'@15..16 "}"';

const features = [
  {
    description:
      'Recovers from errors and builds a lossless syntax tree that keeps every byte, whitespace and comments included.',
    title: 'Parser',
  },
  {
    description:
      'Prints any document in your language consistently, straight from the grammar.',
    title: 'Formatter',
  },
  {
    description:
      'Diagnostics, hover, go to definition, references, rename, semantic tokens, completion and folding, across multi-file workspaces.',
    title: 'Language server',
  },
  {
    description:
      'Generates typed accessors over the syntax tree, so your tools read nodes by name instead of by position.',
    title: 'Typed Rust API',
  },
  {
    description:
      'Exports a Tree-sitter grammar with highlight queries, or a Lark grammar, from the same source.',
    title: 'Tree-sitter and Lark',
  },
  {
    description:
      'The whole toolchain compiles to WebAssembly and runs in the browser. The playground is built on it.',
    title: 'WebAssembly',
  },
];

const commands = [
  {
    args: '<grammar>',
    command: 'check',
    description: 'Check a grammar for errors',
  },
  {
    args: '<grammar> [input]',
    command: 'parse',
    description: 'Parse a file and print its syntax tree',
  },
  {
    args: '<grammar> [input]',
    command: 'format',
    description: 'Format a file',
  },
  {
    args: '<backend> <grammar>',
    command: 'generate',
    description: 'Generate code: rust, tree-sitter or lark',
  },
  {
    args: '[grammar]',
    command: 'serve',
    description: 'Run a language server for a grammar',
  },
];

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
          langue turns a grammar into a parser, a formatter, and a language
          server.
        </h1>
        <p className='text-text-2 mt-6 max-w-[620px] text-lg leading-[1.6]'>
          A language workbench for Rust. Write the grammar once, then use your
          language from the command line, your editor, or the browser.
        </p>
        <div className='mt-10 flex flex-wrap items-center gap-3'>
          <PlaygroundButton />
          <InstallChip />
        </div>
      </section>

      <section className='flex flex-wrap gap-6'>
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

      <section className='pt-[clamp(72px,8vw,112px)]'>
        <h2 className='text-2xl leading-[1.3] font-semibold tracking-[-0.02em]'>
          What one grammar gives you
        </h2>
        <p className='text-text-2 mt-4 max-w-[620px] leading-[1.7]'>
          Rules describe the syntax. Annotations such as{' '}
          <code className='bg-surface rounded px-[5px] py-px text-[0.875em]'>
            @def
          </code>
          ,{' '}
          <code className='bg-surface rounded px-[5px] py-px text-[0.875em]'>
            @ref
          </code>{' '}
          and{' '}
          <code className='bg-surface rounded px-[5px] py-px text-[0.875em]'>
            @scope
          </code>{' '}
          describe how names bind. Everything else follows.
        </p>
        <div className='mt-10 grid grid-cols-[repeat(auto-fit,minmax(min(300px,100%),1fr))] gap-x-10'>
          {features.map((feature) => (
            <div
              className='border-border border-t pt-5 pb-8'
              key={feature.title}
            >
              <h3 className='font-semibold'>{feature.title}</h3>
              <p className='text-text-2 mt-2 text-sm leading-[1.6]'>
                {feature.description}
              </p>
            </div>
          ))}
        </div>
      </section>

      <section className='pt-[clamp(72px,8vw,112px)]'>
        <h2 className='text-2xl leading-[1.3] font-semibold tracking-[-0.02em]'>
          Command line
        </h2>
        <p className='text-text-2 mt-4 max-w-[620px] leading-[1.7]'>
          Install with Cargo, then point any command at a grammar. Commands that
          take an input file read standard input when it is left out.
        </p>
        <div className='border-border mt-10 overflow-hidden rounded-xl border'>
          <div className='bg-surface flex items-center justify-between gap-3 py-2 pr-2 pl-5 font-mono text-[13.5px]'>
            <span className='min-w-0 truncate'>
              <span className='text-text-3 select-none'>$ </span>
              {install}
            </span>
            <CopyButton text={install} />
          </div>
          {commands.map(({ args, command, description }) => (
            <div
              className='border-border flex flex-wrap items-baseline gap-x-6 gap-y-1 border-t px-5 py-3'
              key={command}
            >
              <code className='w-[380px] max-w-full font-mono text-[13.5px]'>
                langue {command} <span className='text-text-3'>{args}</span>
              </code>
              <span className='text-text-2 text-sm'>{description}</span>
            </div>
          ))}
        </div>
      </section>

      <section className='py-[clamp(72px,8vw,112px)]'>
        <h2 className='text-2xl leading-[1.3] font-semibold tracking-[-0.02em]'>
          Try it without installing anything
        </h2>
        <p className='text-text-2 mt-4 mb-8 max-w-[620px] leading-[1.7]'>
          The playground runs langue in your browser. Write a grammar on one
          side and a document in your language on the other.
        </p>
        <PlaygroundButton />
      </section>
    </main>
    <footer className='border-border border-t'>
      <div className='text-text-3 mx-auto flex max-w-[1120px] flex-wrap items-center justify-between gap-4 px-[clamp(20px,3vw,32px)] py-8 text-[13px]'>
        <span>langue is dedicated to the public domain under CC0.</span>
        <nav className='flex gap-6'>
          <Link className='hover:text-text' to='/docs'>
            Docs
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
