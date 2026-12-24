import { cn } from 'cn';
import type { ReactNode } from 'react';

import type { ContentKind } from '@/api/content';
import { ActionContextMenu } from '@/components/action-context-menu';
import type { Action } from '@/components/action-items';
import { ActionMenu } from '@/components/action-menu';
import type { ListRowProps } from '@/components/list/sectioned-list';
import { Thumbnail } from '@/components/thumbnail';

import { kindIcon } from '../model/kinds';

export function ContentRow({
  row,
  kind,
  iconUrl,
  name,
  detail,
  source,
  muted = false,
  title,
  actions,
  children,
}: {
  row: ListRowProps;
  kind: ContentKind;
  iconUrl?: string | null;
  name: string;
  detail: ReactNode;
  source?: ReactNode;
  muted?: boolean;
  title?: string;
  actions: Action[];
  children?: ReactNode;
}) {
  const content = (
    <>
      <span
        className={cn(
          'flex min-w-0 items-center gap-2.5',
          muted && 'opacity-60',
        )}
      >
        <span className={cn('size-7 shrink-0', muted && 'grayscale')}>
          {iconUrl ? (
            <img
              src={iconUrl}
              alt=""
              loading="lazy"
              className="size-full object-cover"
            />
          ) : (
            <Thumbnail
              icon={kindIcon[kind]}
              size="full"
              className="[&_svg]:size-4"
            />
          )}
        </span>
        <span className="truncate font-medium">{name}</span>
      </span>
      <span className="flex min-w-0 items-center gap-1.5 text-muted-foreground tabular-nums">
        {detail}
      </span>
      <span className="flex min-w-0 text-muted-foreground">{source}</span>
      <span className="flex items-center justify-end gap-2">
        {children}
        {actions.length > 0 && (
          <ActionMenu
            actions={actions}
            title={title}
            onOpen={row.onContextMenu}
          />
        )}
      </span>
    </>
  );
  const className = cn(
    row.className,
    'grid grid-cols-[minmax(0,1fr)_minmax(0,11rem)_7rem_8.5rem] items-center gap-4',
  );

  if (actions.length === 0) {
    return (
      <div {...row} tabIndex={-1} aria-busy="true" className={className}>
        {content}
      </div>
    );
  }

  return (
    <ActionContextMenu title={title} actions={actions}>
      <div {...row} className={className}>
        {content}
      </div>
    </ActionContextMenu>
  );
}
