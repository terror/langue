import type { ReactNode } from 'react';

type Props = {
  action?: ReactNode;
  children: ReactNode;
  footer?: ReactNode;
  label: ReactNode;
};

export const Pane = ({ action, children, footer, label }: Props) => (
  <section className='flex h-full min-h-0 flex-col'>
    <header className='flex h-9 shrink-0 items-center justify-between pr-3 pl-5'>
      <div className='text-text-3 min-w-0 text-xs font-medium'>{label}</div>
      {action}
    </header>
    <div className='min-h-0 flex-1'>{children}</div>
    {footer}
  </section>
);

export const PaneAction = ({
  children,
  onClick,
}: {
  children: ReactNode;
  onClick: () => void;
}) => (
  <button
    className='text-text-3 hover:bg-surface hover:text-text h-6 rounded-md px-2 text-xs'
    onClick={onClick}
    type='button'
  >
    {children}
  </button>
);
