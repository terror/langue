export const Logo = ({ className = 'size-3.5' }: { className?: string }) => (
  <svg
    aria-hidden
    className={`text-accent shrink-0 ${className}`}
    fill='currentColor'
    viewBox='0 0 14 14'
  >
    <path d='M0 0H2V7A5 5 0 0 0 12 7V0H14V7A7 7 0 0 1 0 7ZM6 0H8V6H6Z' />
  </svg>
);
