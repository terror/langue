const files = import.meta.glob<string>('../../../docs/*.md', {
  eager: true,
  import: 'default',
  query: '?raw',
});

export const content = (slug: string) => files[`../../../docs/${slug}.md`];
