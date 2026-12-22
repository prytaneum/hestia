import type { ReactNode } from 'react';

export interface TileSubject {
  name: string;
  meta: string;
}

export function TilePreview({
  subject,
  children,
}: {
  subject: TileSubject;
  children: ReactNode;
}) {
  return (
    <div className="w-full max-w-56 border border-border bg-card">
      <div className="relative aspect-square overflow-hidden border-b border-border bg-muted/40">
        {children}
      </div>
      <div className="p-3 pt-2.5">
        <TileText subject={subject} />
      </div>
    </div>
  );
}

export function TileText({ subject }: { subject: TileSubject }) {
  return (
    <>
      <span className="block truncate text-sm font-semibold">
        {subject.name}
      </span>
      <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
        {subject.meta}
      </span>
    </>
  );
}
