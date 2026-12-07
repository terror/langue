import type { Node } from './types';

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

  const visit = (node: Node, id: string, depth: number, parent?: string) => {
    const children = visibleChildren(node, input);

    const inline =
      !node.token && children.length === 1 && children[0].token
        ? children[0]
        : undefined;

    const expandable = !node.token && !inline && children.length > 0;

    const expanded = expandable && !collapsed.has(id);

    result.push({ depth, expandable, expanded, id, inline, node, parent });

    if (!expanded) {
      return;
    }

    children.forEach((child, index) =>
      visit(child, `${id}.${index}`, depth + 1, id)
    );
  };

  visit(root, '0', 0);

  return result;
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
