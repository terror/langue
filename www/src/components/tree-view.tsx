import { type Row, rows } from '@/lib/tree';
import type { Node } from '@/lib/types';
import { ChevronRight } from 'lucide-react';
import { type KeyboardEvent, useMemo, useState } from 'react';

type Props = {
  input: string;
  onSelect: (id: string) => void;
  selected?: string;
  tree: Node;
};

const isProblem = (node: Node) =>
  node.kind === 'ERROR' || (!node.token && node.from === node.to);

const isLiteral = (node: Node) => node.kind.startsWith("'");

const Label = ({ input, row }: { input: string; row: Row }) => {
  const { inline, node } = row;

  if (node.token) {
    return isLiteral(node) ? (
      <span className='text-text-3 font-mono'>{node.kind}</span>
    ) : (
      <>
        <span className='text-text-3'>{node.kind}</span>
        <span className='truncate font-mono'>
          {input.slice(node.from, node.to)}
        </span>
      </>
    );
  }

  return (
    <>
      <span
        className={`font-medium ${isProblem(node) ? 'text-error' : 'text-text'}`}
      >
        {node.kind}
      </span>
      {inline && (
        <span
          className={`truncate font-mono ${isLiteral(inline) ? 'text-text-3' : ''}`}
        >
          {input.slice(inline.from, inline.to)}
        </span>
      )}
    </>
  );
};

export const TreeView = ({ input, onSelect, selected, tree }: Props) => {
  const [collapsed, setCollapsed] = useState(new Set<string>());

  const visible = useMemo(
    () => rows(tree, input, collapsed),
    [tree, input, collapsed]
  );

  const toggle = (id: string, expanded: boolean) => {
    const next = new Set(collapsed);

    if (expanded) {
      next.add(id);
    } else {
      next.delete(id);
    }

    setCollapsed(next);
  };

  const onKeyDown = (event: KeyboardEvent) => {
    const index = visible.findIndex((row) => row.id === selected);
    const row = visible[index];

    const target = (() => {
      switch (event.key) {
        case 'ArrowDown':
          return visible[Math.min(index + 1, visible.length - 1)]?.id;
        case 'ArrowUp':
          return visible[Math.max(index - 1, 0)]?.id;
        case 'ArrowLeft':
          if (row?.expanded) {
            toggle(row.id, true);
            return row.id;
          }
          return row?.parent;
        case 'ArrowRight':
          if (row?.expandable && !row.expanded) {
            toggle(row.id, false);
          }
          return row?.id;
        default:
          return undefined;
      }
    })();

    if (target === undefined) {
      return;
    }

    event.preventDefault();
    onSelect(target);
  };

  return (
    <div
      aria-label='Syntax tree'
      className='focus-visible:ring-accent h-full overflow-auto py-2 text-[13px] outline-none focus-visible:ring-2 focus-visible:ring-inset'
      onKeyDown={onKeyDown}
      role='tree'
      tabIndex={0}
    >
      {visible.map((row) => (
        <div
          aria-expanded={row.expandable ? row.expanded : undefined}
          aria-level={row.depth + 1}
          aria-selected={row.id === selected}
          className={`mx-2 flex h-[22px] cursor-default items-center gap-1.5 rounded pr-3 max-md:h-9 ${
            row.id === selected ? 'bg-tint' : 'hover:bg-surface'
          }`}
          key={row.id}
          onClick={() => onSelect(row.id)}
          role='treeitem'
          style={{ paddingLeft: row.depth * 14 }}
        >
          {row.expandable ? (
            <button
              aria-label={row.expanded ? 'Collapse' : 'Expand'}
              className='text-text-3 flex size-5 shrink-0 items-center justify-center'
              onClick={(event) => {
                event.stopPropagation();
                toggle(row.id, row.expanded);
              }}
              tabIndex={-1}
              type='button'
            >
              <ChevronRight
                className={`size-3.5 transition-transform ${row.expanded ? 'rotate-90' : ''}`}
              />
            </button>
          ) : (
            <span className='w-5 shrink-0' />
          )}
          <span className='flex min-w-0 flex-1 items-center gap-2'>
            <Label input={input} row={row} />
          </span>
          <span className='text-text-3 shrink-0 font-mono text-xs'>
            {row.node.from}..{row.node.to}
          </span>
        </div>
      ))}
    </div>
  );
};
