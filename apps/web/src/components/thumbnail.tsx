import type { Icon } from '@phosphor-icons/react';
import { cn } from 'cn';

const sizes = {
  lg: { box: 'size-9', glyph: 'size-5' },
  '2xl': { box: 'size-16', glyph: 'size-8' },
  full: { box: 'aspect-square w-full', glyph: 'size-1/3' },
} as const;

export function Thumbnail({
  icon: Glyph,
  size = 'lg',
  className,
}: {
  icon: Icon;
  size?: keyof typeof sizes;
  className?: string;
}) {
  const { box, glyph } = sizes[size];
  return (
    <span
      className={cn(
        'relative grid shrink-0 place-items-center overflow-hidden bg-muted text-muted-foreground ring-1 ring-border',
        box,
        className,
      )}
    >
      <Glyph className={glyph} />
    </span>
  );
}
