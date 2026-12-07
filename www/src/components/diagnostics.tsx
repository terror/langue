import { segments } from '@/lib/message';
import { position } from '@/lib/position';
import type { Diagnostic } from '@/lib/types';

type Props = {
  diagnostics: Diagnostic[];
  onSelect: (diagnostic: Diagnostic) => void;
  text: string;
};

export const Diagnostics = ({ diagnostics, onSelect, text }: Props) => {
  if (diagnostics.length === 0) {
    return null;
  }

  return (
    <ul className='border-border max-h-[132px] shrink-0 overflow-y-auto border-t py-1'>
      {diagnostics.map((diagnostic, index) => {
        const { column, line } = position(text, diagnostic.from);

        return (
          <li key={index}>
            <button
              className='hover:bg-surface flex w-full items-start gap-3 px-5 py-1.5 text-left text-[13px] leading-5'
              onClick={() => onSelect(diagnostic)}
              type='button'
            >
              <span
                className={`mt-[7px] size-1.5 shrink-0 rounded-full ${
                  diagnostic.severity === 'error' ? 'bg-error' : 'bg-warning'
                }`}
              />
              <span className='text-text-3 min-w-0 flex-1'>
                {segments(diagnostic.message).map((segment, index) =>
                  segment.code ? (
                    <code className='text-text font-mono' key={index}>
                      {segment.text}
                    </code>
                  ) : (
                    <span key={index}>{segment.text}</span>
                  )
                )}
              </span>
              <span className='text-text-3 shrink-0 font-mono text-xs leading-5'>
                {line}:{column}
              </span>
            </button>
          </li>
        );
      })}
    </ul>
  );
};
