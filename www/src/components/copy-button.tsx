import { useCopied } from '@/lib/use-copied';
import { Check, Copy } from 'lucide-react';

export const CopyButton = ({ text }: { text: string }) => {
  const { copied, copy } = useCopied();

  return (
    <button
      aria-label={copied ? 'Copied' : 'Copy'}
      className='text-text-3 hover:text-text hover:bg-bg flex size-8 shrink-0 items-center justify-center rounded-md'
      onClick={() => copy(text)}
      type='button'
    >
      {copied ? <Check className='size-4' /> : <Copy className='size-4' />}
    </button>
  );
};
