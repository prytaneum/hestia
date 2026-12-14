import { cn } from 'cn';

const tones = {
  on: 'bg-ember',
  warn: 'bg-amber-500',
  off: 'bg-muted-foreground/40',
} as const;

export function StatusDot({
  tone = 'off',
  className,
}: {
  tone?: keyof typeof tones;
  className?: string;
}) {
  return <span className={cn('size-2 shrink-0', tones[tone], className)} />;
}
