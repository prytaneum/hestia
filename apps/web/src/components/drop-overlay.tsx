import { DownloadSimpleIcon } from '@phosphor-icons/react';
import { cn } from 'cn';

export function DropOverlay({
  active,
  title,
  description,
}: {
  active: boolean;
  title: string;
  description?: string;
}) {
  return (
    <div
      aria-hidden={!active}
      className={cn(
        'pointer-events-none absolute inset-0 z-10 flex items-center justify-center rounded-none border-2 border-dashed border-ember bg-background/85 backdrop-blur-sm transition-opacity duration-150 motion-reduce:transition-none',
        active ? 'opacity-100' : 'opacity-0',
      )}
    >
      <div className="flex flex-col items-center gap-2 px-6 text-center">
        <DownloadSimpleIcon className="size-8 text-ember" />
        <p className="font-medium">{title}</p>
        {description && (
          <p className="text-sm text-muted-foreground">{description}</p>
        )}
      </div>
      <span role="status" aria-live="polite" className="sr-only">
        {active ? title : ''}
      </span>
    </div>
  );
}
