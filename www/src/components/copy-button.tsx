import { Check, Copy } from 'lucide-react';
import { useState } from 'react';

export const CopyButton = ({ text }: { text: string }) => {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    await navigator.clipboard.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  return (
    <button
      aria-label={copied ? 'Copied' : 'Copy'}
      className='text-text-3 hover:text-text hover:bg-bg flex size-8 shrink-0 items-center justify-center rounded-md'
      onClick={copy}
      type='button'
    >
      {copied ? <Check className='size-4' /> : <Copy className='size-4' />}
    </button>
  );
};
