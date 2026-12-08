export type Page = {
  section: string;
  slug: string;
  title: string;
};

const sections: [string, [string, string][]][] = [
  [
    'Getting started',
    [
      ['introduction', 'Introduction'],
      ['installation', 'Installation'],
      ['comparisons', 'Comparisons'],
    ],
  ],
  [
    'Tutorials',
    [
      ['calculator', 'A calculator language'],
      ['names-and-scopes', 'Names and scopes'],
      ['typed-rust-api', 'Using the typed Rust API'],
    ],
  ],
  [
    'Grammar',
    [
      ['grammars', 'Grammars'],
      ['annotations', 'Annotations'],
      ['modes', 'Modes'],
      ['precedence', 'Precedence'],
      ['name-resolution', 'Name resolution'],
    ],
  ],
  [
    'Usage',
    [
      ['agent-tooling', 'Agent tooling'],
      ['command-line', 'Command line'],
      ['agents', 'Coding agents'],
      ['editors', 'Editors'],
      ['packaging', 'Packaging'],
      ['rust-api', 'Rust API'],
      ['testing', 'Testing'],
      ['tree-sitter-and-lark', 'Tree-sitter and Lark'],
    ],
  ],
];

export const pages: Page[] = sections.flatMap(([section, entries]) =>
  entries.map(([slug, title]) => ({ section, slug, title }))
);

export const groups = sections.map(([section]) => ({
  pages: pages.filter((page) => page.section === section),
  section,
}));

export const slugify = (text: string) =>
  text
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');

export const headings = (markdown: string) => {
  const result: { id: string; text: string }[] = [];

  let fenced = false;

  for (const line of markdown.split('\n')) {
    if (line.startsWith('```')) {
      fenced = !fenced;
    } else if (!fenced && line.startsWith('## ')) {
      const text = line.slice(3).trim();
      result.push({ id: slugify(text), text });
    }
  }

  return result;
};
