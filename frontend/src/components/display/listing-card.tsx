import type { Icon } from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import { Card } from '@/components/ui/card';
import { Thumbnail } from '@/components/ui/thumbnail';
import { m } from '@/paraglide/messages.js';

export const listingLink =
  'absolute inset-0 rounded-[inherit] outline-none focus-visible:ring-1 focus-visible:ring-ring';

export function ListingCard({
  icon,
  image,
  source,
  title,
  author,
  badges,
  description,
  problem,
  meta,
  action,
  link,
}: {
  icon: Icon;
  image?: string;
  source?: string;
  title: string;
  author?: string;
  badges?: ReactNode;
  description?: string;
  problem?: string;
  meta?: ReactNode;
  action?: ReactNode;
  link?: ReactNode;
}) {
  return (
    <Card
      size="sm"
      className="relative h-24 transition-colors group-hover:bg-muted/40 has-[a:hover]:bg-muted/40"
    >
      {link}
      <div className="flex min-h-0 flex-1 gap-3 px-3">
        <Thumbnail
          src={image}
          source={source}
          icon={icon}
          size="2xl"
          className="size-18"
        />
        <div className="flex min-w-0 flex-1 flex-col">
          <div className="flex items-center gap-2">
            <span className="truncate text-sm font-medium">{title}</span>
            {author && (
              <span className="shrink-0 text-[11px] text-muted-foreground">
                {m['content.browse.by_author']({ name: author })}
              </span>
            )}
            <span className="ml-auto flex shrink-0 items-center gap-1.5">
              {badges}
            </span>
          </div>
          {problem ? (
            <p
              className="mt-1 truncate text-xs text-destructive"
              title={problem}
            >
              {problem}
            </p>
          ) : (
            <p className="mt-1 truncate text-xs text-muted-foreground">
              {description}
            </p>
          )}
          <div className="mt-auto flex min-h-6 items-center gap-3 text-[11px] text-muted-foreground">
            {meta}
            <span className="relative z-10 ml-auto flex shrink-0 items-center gap-2">
              {action}
            </span>
          </div>
        </div>
      </div>
    </Card>
  );
}
