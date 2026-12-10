import type { ReactNode } from 'react';
import { Markdown } from '@/components/display/markdown';
import { Bone } from '@/components/layout/skeleton';
import { m } from '@/paraglide/messages.js';

export function Readme({
  text,
  pending,
  summary,
}: {
  text?: string;
  pending: boolean;
  summary?: string;
}) {
  if (pending) {
    return (
      <div className="max-w-2xl space-y-3">
        <Bone className="h-6 w-48" />
        <Bone className="h-4" />
        <Bone className="h-4 w-4/5" />
        <Bone className="h-4 w-3/5" />
      </div>
    );
  }
  if (text) {
    return (
      <Markdown className="max-w-2xl [&>*:first-child]:mt-0" raw={false}>
        {text}
      </Markdown>
    );
  }
  return (
    <div className="max-w-2xl space-y-2">
      {summary && <p className="text-sm text-foreground/90">{summary}</p>}
      <p className="text-xs text-muted-foreground">
        {m['plugin.manager.detail.noReadme']()}
      </p>
    </div>
  );
}

export function Facts({ rows }: { rows: [string, ReactNode][] }) {
  return (
    <dl className="divide-y divide-border border border-border px-3">
      {rows.map(([label, value]) => (
        <div
          key={label}
          className="flex items-baseline justify-between gap-4 py-2"
        >
          <dt className="shrink-0 text-xs text-muted-foreground">{label}</dt>
          <dd className="min-w-0 text-right text-xs">{value}</dd>
        </div>
      ))}
    </dl>
  );
}

export function AboutLayout({
  main,
  aside,
}: {
  main: ReactNode;
  aside: ReactNode;
}) {
  return (
    <div className="grid gap-6 lg:grid-cols-[1fr_280px]">
      <div className="min-w-0">{main}</div>
      <aside className="space-y-4">{aside}</aside>
    </div>
  );
}
