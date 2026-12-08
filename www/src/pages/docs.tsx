import { Code, RustCode } from '@/components/code';
import { Header } from '@/components/header';
import { groups, headings, pages, slugify } from '@/lib/docs';
import { content } from '@/lib/docs-content';
import {
  Children,
  type ReactElement,
  type ReactNode,
  isValidElement,
  useState,
} from 'react';
import Markdown, { type Components } from 'react-markdown';
import { Link, Navigate, useParams } from 'react-router';
import remarkGfm from 'remark-gfm';

const text = (node: ReactNode): string =>
  Children.toArray(node)
    .map((child) =>
      typeof child === 'string' || typeof child === 'number'
        ? String(child)
        : isValidElement<{ children?: ReactNode }>(child)
          ? text(child.props.children)
          : ''
    )
    .join('');

const components: Components = {
  a: ({ children, href = '' }) =>
    href.startsWith('/') ? (
      <Link className='docs-link' to={href}>
        {children}
      </Link>
    ) : (
      <a className='docs-link' href={href}>
        {children}
      </a>
    ),
  code: ({ children }) => (
    <code className='bg-surface rounded px-[5px] py-px font-mono text-[0.875em]'>
      {children}
    </code>
  ),
  h2: ({ children }) => (
    <h2
      className='mt-12 mb-4 scroll-mt-6 text-xl leading-[1.3] font-semibold tracking-[-0.02em]'
      id={slugify(text(children))}
    >
      {children}
    </h2>
  ),
  li: ({ children }) => <li className='mt-1.5'>{children}</li>,
  p: ({ children }) => <p className='mt-4'>{children}</p>,
  pre: ({ children }) => {
    const code = Children.only(children) as ReactElement<{
      children?: ReactNode;
      className?: string;
    }>;

    const language = code.props.className?.replace('language-', '');

    const source = text(code.props.children).replace(/\n$/, '');

    return (
      <div className='border-border my-5 overflow-hidden rounded-xl border'>
        {language === 'langue' ? (
          <Code text={source} />
        ) : language === 'rust' ? (
          <RustCode text={source} />
        ) : (
          <pre className='overflow-x-auto p-5 font-mono text-[13px] leading-[1.7]'>
            {source}
          </pre>
        )}
      </div>
    );
  },
  table: ({ children }) => (
    <div className='my-5 overflow-x-auto'>
      <table className='w-full text-sm'>{children}</table>
    </div>
  ),
  td: ({ children }) => (
    <td className='border-border border-t px-4 py-2.5 align-top first:pl-0 first:font-mono'>
      {children}
    </td>
  ),
  th: ({ children }) => (
    <th className='text-text-3 px-4 py-2.5 text-left text-[13px] font-medium first:pl-0'>
      {children}
    </th>
  ),
  ul: ({ children }) => <ul className='mt-4 list-disc pl-5'>{children}</ul>,
};

const Sidebar = ({ current }: { current: string }) => (
  <nav className='flex flex-col gap-6 text-sm'>
    {groups.map(({ pages, section }) => (
      <div key={section}>
        <div className='text-text-3 mb-2 px-2.5 text-xs font-semibold'>
          {section}
        </div>
        {pages.map((page) => (
          <Link
            aria-current={page.slug === current ? 'page' : undefined}
            className={`block rounded-md px-2.5 py-1.5 ${
              page.slug === current
                ? 'bg-surface text-text font-medium'
                : 'text-text-2 hover:text-text'
            }`}
            key={page.slug}
            to={`/docs/${page.slug}`}
          >
            {page.title}
          </Link>
        ))}
      </div>
    ))}
  </nav>
);

export const DocsPage = () => {
  const { slug = '' } = useParams();
  const [menu, setMenu] = useState(false);

  const index = pages.findIndex((page) => page.slug === slug);
  const markdown = content(slug);

  if (index === -1 || markdown === undefined) {
    return <Navigate replace to='/docs/introduction' />;
  }

  const page = pages[index];
  const previous = pages[index - 1];
  const next = pages[index + 1];
  const outline = headings(markdown);

  return (
    <div className='bg-bg text-text min-h-dvh text-base'>
      <Header wide />
      <div className='px-5 py-2 md:hidden'>
        <button
          aria-expanded={menu}
          className='text-text-2 text-sm font-medium'
          onClick={() => setMenu(!menu)}
          type='button'
        >
          {menu ? 'Close menu' : 'Menu'}
        </button>
        {menu && (
          <div className='py-4' onClick={() => setMenu(false)}>
            <Sidebar current={slug} />
          </div>
        )}
      </div>
      <div className='mx-auto flex max-w-[1280px] gap-14 px-[clamp(20px,3vw,32px)]'>
        <aside className='sticky top-0 hidden max-h-dvh w-[230px] shrink-0 overflow-y-auto pt-10 pb-10 md:block'>
          <Sidebar current={slug} />
        </aside>
        <main className='min-w-0 flex-1 pt-12 pb-24'>
          <article className='max-w-[720px] leading-[1.7]'>
            <div className='text-text-3 text-xs font-semibold'>
              {page.section}
            </div>
            <h1 className='mt-2 text-[32px] leading-[1.2] font-semibold tracking-[-0.025em]'>
              {page.title}
            </h1>
            <div className='text-text-2'>
              <Markdown components={components} remarkPlugins={[remarkGfm]}>
                {markdown}
              </Markdown>
            </div>
            <nav className='mt-16 grid grid-cols-2 gap-4'>
              {previous ? (
                <Link
                  className='border-border hover:bg-surface rounded-[10px] border px-5 py-4'
                  to={`/docs/${previous.slug}`}
                >
                  <div className='text-text-3 text-[13px]'>Previous</div>
                  <div className='font-medium'>← {previous.title}</div>
                </Link>
              ) : (
                <div />
              )}
              {next && (
                <Link
                  className='border-border hover:bg-surface rounded-[10px] border px-5 py-4 text-right'
                  to={`/docs/${next.slug}`}
                >
                  <div className='text-text-3 text-[13px]'>Next</div>
                  <div className='font-medium'>{next.title} →</div>
                </Link>
              )}
            </nav>
            <a
              className='text-text-3 hover:text-text mt-6 inline-block text-[13px]'
              href={`https://github.com/terror/langue/edit/master/docs/${slug}.md`}
            >
              Edit this page on GitHub
            </a>
          </article>
        </main>
        {outline.length > 0 && (
          <aside className='sticky top-0 hidden max-h-dvh w-[180px] shrink-0 overflow-y-auto pt-12 text-[13px] min-[1200px]:block'>
            <div className='text-text-3 mb-2 text-xs font-semibold'>
              On this page
            </div>
            {outline.map((heading) => (
              <a
                className='text-text-2 hover:text-text block py-1'
                href={`#${heading.id}`}
                key={heading.id}
              >
                {heading.text}
              </a>
            ))}
          </aside>
        )}
      </div>
    </div>
  );
};
