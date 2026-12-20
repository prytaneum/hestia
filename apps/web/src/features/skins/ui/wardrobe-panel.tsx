import type { ReactNode } from 'react';

export function WardrobePanel({
  title,
  menu,
  detail,
  children,
}: {
  title: string;
  menu?: ReactNode;
  detail?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className="flex w-72 flex-col items-center gap-3">
      <div className="relative flex max-w-full items-center">
        <h1
          aria-live="polite"
          className="truncate text-2xl font-bold tracking-tight"
        >
          {title}
        </h1>
        {menu && <div className="absolute left-full ml-1">{menu}</div>}
      </div>
      <div className="flex h-7 items-center text-xs text-muted-foreground">
        {detail}
      </div>
      <div className="flex gap-2">{children}</div>
    </div>
  );
}
