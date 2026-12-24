import { Link, type LinkProps } from '@tanstack/react-router';
import { cn } from 'cn';
import type { ComponentProps, ReactNode } from 'react';

interface CollectionItemProps
  extends Omit<ComponentProps<'div'>, 'children' | 'className'> {
  icon: ReactNode;
  name: string;
  page: LinkProps;
  version: string;
  detail: string;
  status?: ReactNode;
  control?: ReactNode;
  dimmed?: boolean;
}

export function CollectionTile({
  icon,
  name,
  page,
  version,
  detail,
  status,
  control,
  progress,
  active = false,
  dimmed = false,
  ...props
}: CollectionItemProps & { progress?: ReactNode; active?: boolean }) {
  return (
    <div
      {...props}
      className={cn(
        'group relative flex flex-col overflow-hidden border bg-card transition-colors has-[a:focus-visible]:ring-1 has-[a:focus-visible]:ring-ring',
        active ? 'border-ember' : 'border-border hover:border-ember/40',
        dimmed && 'opacity-50',
      )}
    >
      <div className="relative w-full shrink-0 border-b border-border">
        <div className="transition-[filter] group-hover:brightness-90">
          {icon}
        </div>
        {progress}
      </div>

      <div className="w-full min-w-0 p-3 pt-2.5">
        <ItemLink name={name} page={page} />
        <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
          {version}
        </span>
        <span className="mt-0.5 block truncate text-[11px] text-muted-foreground">
          {detail}
        </span>
      </div>

      {status && <div className="absolute top-2 left-2">{status}</div>}
      {control && (
        <div className="pointer-events-none absolute inset-x-0 top-0 z-10 aspect-square opacity-0 transition-opacity duration-150 group-focus-within:opacity-100 group-hover:opacity-100">
          <div className="absolute right-3 bottom-3 grid *:pointer-events-auto">
            {control}
          </div>
        </div>
      )}
    </div>
  );
}

export function CollectionRow({
  icon,
  name,
  page,
  version,
  detail,
  status,
  control,
  dimmed = false,
  ...props
}: CollectionItemProps) {
  return (
    <div
      {...props}
      className={cn(
        'group relative flex items-center gap-3 overflow-hidden px-3 py-2.5 transition-colors hover:bg-muted/40 has-[a:focus-visible]:ring-1 has-[a:focus-visible]:ring-ring has-[a:focus-visible]:ring-inset',
        dimmed && 'opacity-50',
      )}
    >
      {icon}
      <div className="min-w-0 flex-1">
        <ItemLink name={name} page={page} />
        <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
          {`${version} · ${detail}`}
        </span>
      </div>
      {status}
      <div className="relative z-10">{control}</div>
    </div>
  );
}

function ItemLink({ name, page }: { name: string; page: LinkProps }) {
  return (
    <Link
      {...page}
      className="block truncate text-sm font-semibold outline-none after:absolute after:inset-0"
    >
      {name}
    </Link>
  );
}
