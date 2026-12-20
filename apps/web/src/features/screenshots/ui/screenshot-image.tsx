import { ImageBrokenIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useState } from 'react';

import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

type LoadState = 'loading' | 'ready' | 'failed';

export function ScreenshotImage({
  src,
  alt,
  className,
}: {
  src: string;
  alt: string;
  className?: string;
}) {
  const [state, setState] = useState<LoadState>('loading');

  return (
    <span className="relative grid size-full place-items-center overflow-hidden bg-muted">
      {state === 'loading' && (
        <Spinner className="absolute text-muted-foreground" />
      )}
      {state === 'failed' ? (
        <ImageBrokenIcon
          className="size-6 text-muted-foreground"
          aria-label={m['app.screenshots.unreadable']()}
        />
      ) : (
        <img
          src={src}
          alt={alt}
          draggable={false}
          onLoad={() => setState('ready')}
          onError={() => setState('failed')}
          className={cn(
            'size-full transition-opacity duration-150',
            state === 'loading' && 'opacity-0',
            className,
          )}
        />
      )}
    </span>
  );
}
