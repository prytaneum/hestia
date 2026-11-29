import type { Icon } from '@phosphor-icons/react';
import { type ReactNode, useState } from 'react';

import { remoteImage } from '@/lib/remote-image';
import { cn } from '@/lib/utils';

const sizes = {
  xs: { box: 'size-6', glyph: 'size-3.5' },
  sm: { box: 'size-7', glyph: 'size-4' },
  md: { box: 'size-8', glyph: 'size-4.5' },
  lg: { box: 'size-9', glyph: 'size-5' },
  xl: { box: 'size-12', glyph: 'size-6' },
  '2xl': { box: 'size-16', glyph: 'size-8' },
  full: { box: 'aspect-square w-full', glyph: 'size-1/3' },
} as const;

const PIXEL_ART_WIDTH = 32;

export function Thumbnail({
  src,
  source,
  fallback,
  icon: Glyph,
  size = 'sm',
  className,
  children,
}: {
  src?: string;
  source?: string;
  fallback?: string;
  icon: Icon;
  size?: keyof typeof sizes;
  className?: string;
  children?: ReactNode;
}) {
  const [broken, setBroken] = useState<string[]>([]);
  const [pixelArt, setPixelArt] = useState<string | null>(null);
  const { box, glyph } = sizes[size];
  const shown = [src, fallback].find(
    (candidate) => candidate && !broken.includes(candidate),
  );

  return (
    <span
      className={cn(
        'relative grid shrink-0 place-items-center overflow-hidden bg-muted text-muted-foreground ring-1 ring-border',
        box,
        className,
      )}
    >
      {!shown ? (
        <Glyph className={glyph} />
      ) : (
        <img
          src={remoteImage(shown, shown === src ? source : undefined)}
          alt=""
          onError={() => setBroken((failed) => [...failed, shown])}
          onLoad={(e) =>
            setPixelArt(
              e.currentTarget.naturalWidth > 0 &&
                e.currentTarget.naturalWidth < PIXEL_ART_WIDTH
                ? shown
                : null,
            )
          }
          className={cn(
            'size-full object-contain',
            pixelArt === shown && '[image-rendering:pixelated]',
          )}
        />
      )}
      {children}
    </span>
  );
}

export function pngSource(...sources: (string | undefined)[]) {
  const source = sources.find((candidate) => !!candidate);
  return source ? `data:image/png;base64,${source}` : undefined;
}
