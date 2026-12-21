import type { ReactNode } from 'react';

export function DetailHero({
  media,
  name,
  status,
  meta,
  actions,
  notice,
}: {
  media: ReactNode;
  name: string;
  status?: ReactNode;
  meta: ReactNode;
  actions: ReactNode;
  notice?: ReactNode;
}) {
  return (
    <div className="flex flex-col gap-4 pb-4">
      <div className="flex items-center gap-4">
        {media}
        <div className="min-w-0 flex-1">
          <div className="flex min-w-0 items-center gap-2.5">
            <h1 className="truncate font-heading text-lg font-semibold">
              {name}
            </h1>
            {status}
          </div>
          <div className="mt-1 flex flex-col gap-0.5 text-sm text-muted-foreground">
            {meta}
          </div>
        </div>
        <div className="flex shrink-0 items-center gap-2">{actions}</div>
      </div>
      {notice}
    </div>
  );
}
