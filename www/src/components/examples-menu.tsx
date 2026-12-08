import type { Example } from '@/lib/examples';
import { step } from '@/lib/menu';
import { Check, ChevronDown } from 'lucide-react';
import { type KeyboardEvent, useEffect, useRef, useState } from 'react';

type Props = {
  current?: string;
  examples: Example[];
  onSelect: (example: Example) => void;
};

export const ExamplesMenu = ({ current, examples, onSelect }: Props) => {
  const [open, setOpen] = useState(false);
  const container = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const items = useRef<(HTMLButtonElement | null)[]>([]);

  useEffect(() => {
    if (!open) {
      return;
    }

    const index = examples.findIndex((example) => example.name === current);

    items.current[Math.max(index, 0)]?.focus();

    const close = (event: Event) => {
      if (event instanceof KeyboardEvent) {
        if (event.key === 'Escape') {
          setOpen(false);
          trigger.current?.focus();
        }

        return;
      }

      if (!container.current?.contains(event.target as Element)) {
        setOpen(false);
      }
    };

    document.addEventListener('mousedown', close);
    document.addEventListener('keydown', close);

    return () => {
      document.removeEventListener('mousedown', close);
      document.removeEventListener('keydown', close);
    };
  }, [open, current, examples]);

  const onTriggerKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      setOpen(true);
    }
  };

  const onMenuKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'Tab') {
      setOpen(false);
      return;
    }

    const index = items.current.findIndex(
      (item) => item === document.activeElement
    );

    const next = step(event.key, index, examples.length);

    if (next === undefined) {
      return;
    }

    event.preventDefault();
    items.current[next]?.focus();
  };

  return (
    <div className='relative' ref={container}>
      <button
        aria-expanded={open}
        aria-haspopup='menu'
        className='border-border hover:bg-surface flex h-7 items-center gap-1.5 rounded-md border px-2.5 text-[13px]'
        onClick={() => setOpen(!open)}
        onKeyDown={onTriggerKeyDown}
        ref={trigger}
        type='button'
      >
        {current ?? 'Examples'}
        <ChevronDown className='text-text-3 size-3.5' />
      </button>
      {open && (
        <div
          className='border-border bg-bg absolute top-9 left-0 z-10 w-[200px] rounded-lg border p-1 shadow-[0_8px_24px_var(--shadow)]'
          onKeyDown={onMenuKeyDown}
          role='menu'
        >
          {examples.map((example, index) => (
            <button
              className='hover:bg-surface focus-visible:bg-surface flex h-8 w-full items-center justify-between rounded px-2.5 text-left text-[13px] focus-visible:outline-none'
              key={example.name}
              onClick={() => {
                onSelect(example);
                setOpen(false);
                trigger.current?.focus();
              }}
              ref={(item) => {
                items.current[index] = item;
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
