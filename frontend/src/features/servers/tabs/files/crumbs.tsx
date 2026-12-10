import { CaretRightIcon, HouseIcon } from '@phosphor-icons/react';

import { pathCrumbs } from '@/features/servers/lib';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';

export function Crumbs({
  path,
  onNavigate,
}: {
  path: string;
  onNavigate: (path: string) => void;
}) {
  const crumb =
    'px-1 py-0.5 font-mono text-xs text-muted-foreground outline-none hover:text-foreground focus-visible:ring-1 focus-visible:ring-ring';
  return (
    <nav
      aria-label={m['server.files.path']()}
      className="flex min-w-0 flex-1 items-center gap-0.5"
    >
      <button
        type="button"
        aria-label={m['server.files.root']()}
        className={crumb}
        onClick={() => onNavigate('')}
      >
        <HouseIcon className="size-3.5" />
      </button>
      {pathCrumbs(path).map((part, i, all) => (
        <span key={part.path} className="flex min-w-0 items-center gap-0.5">
          <CaretRightIcon className="size-3 shrink-0 text-muted-foreground/60" />
          <button
            type="button"
            className={cn(
              crumb,
              'truncate',
              i === all.length - 1 && 'text-foreground',
            )}
            onClick={() => onNavigate(part.path)}
          >
            {part.name}
          </button>
        </span>
      ))}
    </nav>
  );
}
