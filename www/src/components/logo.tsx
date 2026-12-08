export const Logo = ({
  className = 'h-3.5 w-auto',
}: {
  className?: string;
}) => (
  <svg
    aria-hidden
    className={`text-accent shrink-0 ${className}`}
    fill='currentColor'
    viewBox='0 0 20 16'
  >
    <path d='M0 3.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0ZM0 12.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0ZM5 3.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0ZM5 12.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0ZM11 5H20V7H11ZM11 9H20V11H11Z' />
  </svg>
);
