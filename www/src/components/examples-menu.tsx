import type { Example } from '@/lib/examples';
import { Check, ChevronDown } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

type Props = {
  current?: string;
  examples: Example[];
  onSelect: (example: Example) => void;
};

export const ExamplesMenu = ({ current, examples, onSelect }: Props) => {
  const [open, setOpen] = useState(false);
  const container = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) {
      return;
    }

    const close = (event: Event) => {
      if (
        event instanceof KeyboardEvent
          ? event.key === 'Escape'
          : !container.current?.contains(event.target as Element)
      ) {
        setOpen(false);
      }
    };

    document.addEventListener('mousedown', close);
    document.addEventListener('keydown', close);

    return () => {
      document.removeEventListener('mousedown', close);
      document.removeEventListener('keydown', close);
    };
  }, [open]);

  return (
    <div className='relative' ref={container}>
      <button
        aria-expanded={open}
        aria-haspopup='menu'
        className='border-border hover:bg-surface flex h-7 items-center gap-1.5 rounded-md border px-2.5 text-[13px]'
        onClick={() => setOpen(!open)}
        type='button'
      >
        {current ?? 'Examples'}
        <ChevronDown className='text-text-3 size-3.5' />
      </button>
      {open && (
        <div
          className='border-border bg-bg absolute top-9 left-0 z-10 w-[200px] rounded-lg border p-1 shadow-[0_8px_24px_var(--shadow)]'
          role='menu'
        >
          {examples.map((example) => (
            <button
              className='hover:bg-surface focus-visible:bg-surface flex h-8 w-full items-center justify-between rounded px-2.5 text-left text-[13px] focus-visible:outline-none'
              key={example.name}
              onClick={() => {
                onSelect(example);
                setOpen(false);
              }}
              role='menuitem'
              type='button'
            >
              {example.name}
              {example.name === current && (
                <Check className='text-text-3 size-3.5' />
              )}
            </button>
          ))}
        </div>
      )}
    </div>
  );
};
