import type { ReactNode } from 'react';

export function DetailHero({
  media,
  name,
  badges,
  actions,
  notice,
}: {
  media: ReactNode;
  name: string;
  badges: ReactNode;
  actions: ReactNode;
  notice?: ReactNode;
}) {
  return (
    <div className="flex flex-col gap-4 pb-4">
      <div className="flex items-center gap-4">
        {media}
        <div className="min-w-0 flex-1">
          <h1 className="truncate font-heading text-lg font-semibold">
            {name}
          </h1>
          <div className="mt-2 flex flex-wrap items-center gap-1.5">
            {badges}
          </div>
        </div>
        <div className="flex shrink-0 items-center gap-2">{actions}</div>
      </div>
      {notice}
    </div>
  );
}
