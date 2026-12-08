import { type Tab, tabs } from './share';

export const outputs = [
  { label: 'Tree', value: 'tree' },
  { label: 'Formatted', value: 'formatted' },
  { label: 'Rust', value: 'rust' },
  { label: 'Tree-sitter', value: 'tree-sitter' },
  { label: 'TextMate', value: 'textmate' },
  { label: 'GBNF', value: 'gbnf' },
] as const;

export type Output = (typeof outputs)[number]['value'];

export const playgroundTab = (output: Output): Tab =>
  tabs.find((tab) => tab === output) ?? 'tree';
