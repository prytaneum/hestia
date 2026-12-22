import type { Icon, IconWeight } from '@phosphor-icons/react';
import { cn } from 'cn';
import type { CSSProperties } from 'react';

const sizes = {
  lg: { box: 'size-9', glyph: 'size-5' },
  '2xl': { box: 'size-16', glyph: 'size-8' },
  full: { box: 'aspect-square w-full', glyph: 'size-1/3' },
} as const;

export function Thumbnail({
  icon: Glyph,
  weight,
  src,
  size = 'lg',
  className,
  style,
}: {
  icon: Icon;
  weight?: IconWeight;
  src?: string | null;
  size?: keyof typeof sizes;
  className?: string;
  style?: CSSProperties;
}) {
  const { box, glyph } = sizes[size];
  return (
    <span
      className={cn(
        'relative grid shrink-0 place-items-center overflow-hidden bg-muted text-muted-foreground ring-1 ring-border',
        box,
        className,
      )}
      style={style}
    >
      {src ? (
        <img src={src} alt="" className="size-full object-cover" />
      ) : (
        <Glyph weight={weight} className={glyph} />
      )}
    </span>
  );
}
