import { Plus, X } from 'lucide-react';
import { type KeyboardEvent, useState } from 'react';

type Props = {
  active: number;
  names: string[];
  onAdd: () => void;
  onClose: (index: number) => void;
  onRename: (index: number, name: string) => void;
  onSelect: (index: number) => void;
};

export const FileTabs = ({
  active,
  names,
  onAdd,
  onClose,
  onRename,
  onSelect,
}: Props) => {
  const [editing, setEditing] = useState<number>();

  const commit = (index: number, name: string) => {
    setEditing(undefined);
    onRename(index, name);
  };

  const keyDown = (index: number, event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') {
      commit(index, event.currentTarget.value);
    } else if (event.key === 'Escape') {
      setEditing(undefined);
    }
  };

  return (
    <span className='flex h-9 min-w-0 items-stretch gap-4' role='tablist'>
      {names.map((name, index) =>
        editing === index ? (
          <input
            aria-label='File name'
            autoFocus
            className='border-text text-text w-[14ch] border-b-[1.5px] bg-transparent text-xs font-medium outline-none'
            defaultValue={name}
            key={name}
            onBlur={(event) => commit(index, event.currentTarget.value)}
            onFocus={(event) => event.currentTarget.select()}
            onKeyDown={(event) => keyDown(index, event)}
          />
        ) : (
          <span
            className={`group flex shrink-0 items-center gap-1 border-b-[1.5px] ${
              active === index
                ? 'border-text text-text'
                : 'text-text-3 hover:text-text border-transparent'
            }`}
            key={name}
          >
            <button
              aria-selected={active === index}
              className='text-xs font-medium'
              onClick={() => onSelect(index)}
              onDoubleClick={() => setEditing(index)}
              role='tab'
              title='Double-click to rename'
              type='button'
            >
              {name}
            </button>
            {names.length > 1 && (
              <button
                aria-label={`Close ${name}`}
                className={`text-text-3 hover:text-text rounded-sm ${
                  active === index ? '' : 'invisible group-hover:visible'
                }`}
                onClick={() => onClose(index)}
                type='button'
              >
                <X className='size-3' />
              </button>
            )}
          </span>
        )
      )}
      <button
        aria-label='New file'
        className='text-text-3 hover:text-text flex shrink-0 items-center'
        onClick={onAdd}
        title='New file'
        type='button'
      >
        <Plus className='size-3.5' />
      </button>
    </span>
  );
};
