import { CopyButton } from '@/components/copy-button';
import { Header } from '@/components/header';
import { Suspense, lazy } from 'react';
import { Link } from 'react-router';

const headline = 'Languages from a single grammar.';

const install = 'cargo install langue';

const subline =
  'Write one grammar. langue derives the parser, formatter, language server and editor support.';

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

const Demo = lazy(() =>
  import('@/components/demo').then(({ Demo }) => ({ default: Demo }))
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

      <section className='box-content h-[880px] pb-[clamp(72px,8vw,112px)] md:h-[600px]'>
        <Suspense
          fallback={
            <div className='border-border text-text-3 flex h-full items-center justify-center rounded-xl border text-[13px]'>
              Loading…
            </div>
          }
        >
          <Demo />
        </Suspense>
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
