import type { ReactNode } from 'react';

export const Stale = ({
  children,
  stale,
}: {
  children: ReactNode;
  stale: boolean;
}) => (
  <div className='flex h-full flex-col'>
    {stale && (
      <p className='text-text-3 shrink-0 px-5 pt-2 text-xs'>
        Grammar has errors. Showing the last valid result.
      </p>
    )}
    <div className={`min-h-0 flex-1 ${stale ? 'opacity-45' : ''}`}>
      {children}
    </div>
  </div>
);
