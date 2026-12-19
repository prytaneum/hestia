import { cn } from 'cn';

const SQUARES = [
  { x: 0, delay: '[animation-delay:0s]' },
  { x: 6, delay: '[animation-delay:0.3s]' },
  { x: 12, delay: '[animation-delay:0.6s]' },
];

function Spinner({ className, ...props }: React.ComponentProps<'svg'>) {
  return (
    <svg
      data-slot="spinner"
      role="status"
      aria-label="Loading"
      viewBox="0 0 16 16"
      fill="currentColor"
      className={cn('size-4', className)}
      {...props}
    >
      {SQUARES.map(({ x, delay }) => (
        <rect
          key={x}
          x={x}
          y={6}
          width={4}
          height={4}
          className={cn('animate-step opacity-25', delay)}
        />
      ))}
    </svg>
  );
}

export { Spinner };
