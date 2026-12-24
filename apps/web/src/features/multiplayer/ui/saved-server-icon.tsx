import { HardDrivesIcon } from '@phosphor-icons/react';
import { cn } from 'cn';

export function SavedServerIcon({
  src,
  className,
}: {
  src: string | null;
  className?: string;
}) {
  return (
    <span
      className={cn(
        'grid size-full place-items-center overflow-hidden bg-muted text-muted-foreground/70',
        className,
      )}
    >
      {src ? (
        <img
          src={src}
          alt=""
          className="size-full object-cover [image-rendering:pixelated]"
        />
      ) : (
        <HardDrivesIcon className="size-1/4 min-h-4 min-w-4" />
      )}
    </span>
  );
}
