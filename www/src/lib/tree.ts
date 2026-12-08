import type { Element } from './types';

export type Node = {
  children: Node[];
  from: number;
  kind: string;
  to: number;
  token: boolean;
};

export type Row = {
  depth: number;
  expandable: boolean;
  expanded: boolean;
  id: string;
  inline?: Node;
  node: Node;
  parent?: string;
};

export const visibleChildren = (node: Node, input: string) =>
  node.children.filter(
    (child) => !child.token || input.slice(child.from, child.to).trim() !== ''
  );

export const rows = (root: Node, input: string, collapsed: Set<string>) => {
  const result: Row[] = [];

  const pending: Omit<Row, 'expandable' | 'expanded' | 'inline'>[] = [
    { depth: 0, id: '0', node: root },
  ];

  for (let next = pending.pop(); next; next = pending.pop()) {
    const { depth, id, node, parent } = next;

    const children = visibleChildren(node, input);

    const inline =
      !node.token && children.length === 1 && children[0].token
        ? children[0]
        : undefined;

    const expandable = !node.token && !inline && children.length > 0;

    const expanded = expandable && !collapsed.has(id);

    result.push({ depth, expandable, expanded, id, inline, node, parent });

    if (!expanded) {
      continue;
    }

    for (let index = children.length - 1; index >= 0; index--) {
      pending.push({
        depth: depth + 1,
        id: `${id}.${index}`,
        node: children[index],
        parent: id,
      });
    }
  }

  return result;
};

export const build = (elements: Element[]) => {
  const nodes: Node[] = elements.map(({ from, kind, to, token }) => ({
    children: [],
    from,
    kind,
    to,
    token,
  }));

  elements.forEach(({ parent }, index) => {
    if (parent !== undefined) {
      nodes[parent].children.push(nodes[index]);
    }
  });

  return nodes[0];
};

export const find = (root: Node, input: string, id: string) => {
  let node: Node | undefined = root;

  for (const index of id.split('.').slice(1)) {
    node = node && visibleChildren(node, input)[Number(index)];
  }

  return node;
};

export const nodeAt = (root: Node, input: string, offset: number) => {
  let id = '0';
  let node = root;

  for (;;) {
    const children = visibleChildren(node, input);

    const index = children.findIndex(
      (child) =>
        !child.token &&
        child.from <= offset &&
        (offset < child.to || child.from === child.to)
    );

    if (index === -1) {
      return id;
    }

    id = `${id}.${index}`;
    node = children[index];
  }
};
