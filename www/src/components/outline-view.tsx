import type { Outline } from '@/lib/lsp';

type Props = {
  onSelect: (symbol: Outline) => void;
  symbols: Outline[];
};

type Row = { depth: number; symbol: Outline };

const rows = (symbols: Outline[], depth = 0): Row[] =>
  symbols.flatMap((symbol) => [
    { depth, symbol },
    ...rows(symbol.children, depth + 1),
  ]);

export const OutlineView = ({ onSelect, symbols }: Props) => {
  const visible = rows(symbols);

  if (visible.length === 0) {
    return <p className='text-text-3 px-5 py-3'>No symbols</p>;
  }

  return (
    <div aria-label='Outline' className='h-full overflow-auto py-2' role='list'>
      {visible.map(({ depth, symbol }) => (
        <button
          className='hover:bg-surface mx-2 flex h-[22px] w-[calc(100%-16px)] items-center gap-2 rounded pr-3 text-left max-md:h-9'
          key={`${symbol.from}:${symbol.name}`}
          onClick={() => onSelect(symbol)}
          role='listitem'
          style={{ paddingLeft: depth * 14 + 26 }}
          type='button'
        >
          <span className='truncate font-mono'>{symbol.name}</span>
          <span className='text-text-3'>{symbol.kind}</span>
        </button>
      ))}
    </div>
  );
};
