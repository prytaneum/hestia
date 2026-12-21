import { cn } from 'cn';
import { memo, useCallback, useEffect, useState } from 'react';

import {
  Popover,
  PopoverContent,
  PopoverHeader,
  PopoverTitle,
  PopoverTrigger,
} from '@/components/ui/popover';
import { Spinner } from '@/components/ui/spinner';
import { type ById, withEntry } from '@/lib/by-id';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import {
  type ActivityItem,
  type ActivitySource,
  activitySources,
} from '../registry';
import { ActivityRow } from './activity-bar-row';

const BAR =
  'flex h-7 shrink-0 items-center gap-2 border-t border-border px-4 text-xs text-muted-foreground';

type Report = (id: string, items: ActivityItem[]) => void;

export function ActivityBar() {
  const sources = useRegistry(activitySources);
  const [reported, setReported] = useState<ById<ActivityItem[]>>({});
  const [open, setOpen] = useState(false);
  const report = useCallback<Report>(
    (id, items) =>
      setReported((prev) =>
        items.length === 0 && !prev[id]
          ? prev
          : withEntry(prev, id, items.length > 0 ? items : null),
      ),
    [],
  );
  const items = sources.flatMap((source) => reported[source.id] ?? []);
  const [first, ...rest] = items;

  return (
    <>
      {sources.map((source) => (
        <Collector key={source.id} source={source} report={report} />
      ))}
      {first ? (
        <Popover open={open} onOpenChange={setOpen}>
          <PopoverTrigger
            render={
              <button
                type="button"
                aria-label={m['app.activity.title']()}
                className={cn(
                  BAR,
                  'transition-colors outline-none hover:bg-muted/50 focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset',
                )}
              />
            }
          >
            <Spinner className="size-3.5" />
            <span className="truncate text-foreground">{first.title}</span>
            {first.detail && <span className="shrink-0">· {first.detail}</span>}
            <span className="flex-1" />
            <BarProgress item={first} />
            {rest.length > 0 && (
              <span className="shrink-0 tabular-nums">
                {m['app.activity.more']({ count: String(rest.length) })}
              </span>
            )}
          </PopoverTrigger>
          <PopoverContent side="top" align="end" className="w-80">
            <PopoverHeader>
              <PopoverTitle>{m['app.activity.title']()}</PopoverTitle>
            </PopoverHeader>
            <ul className="-mx-1.5 flex max-h-96 flex-col overflow-y-auto">
              {items.map((item) => (
                <li key={item.id}>
                  <ActivityRow
                    item={item}
                    onOpen={() => {
                      item.open?.();
                      setOpen(false);
                    }}
                  />
                </li>
              ))}
            </ul>
          </PopoverContent>
        </Popover>
      ) : (
        <div className={BAR}>{m['app.activity.idle']()}</div>
      )}
    </>
  );
}

function BarProgress({ item }: { item: ActivityItem }) {
  const known = item.total > 0;
  const percent = known ? Math.round((item.done / item.total) * 100) : 0;

  return (
    <span className="flex shrink-0 items-center gap-2">
      <span className="h-1 w-32 overflow-hidden bg-muted">
        {known ? (
          <span
            className="block h-full bg-primary transition-[width] duration-200"
            style={{ width: `${percent}%` }}
          />
        ) : (
          <span className="block h-full w-1/3 animate-pulse bg-primary/60" />
        )}
      </span>
      {known && <span className="w-8 text-right tabular-nums">{percent}%</span>}
    </span>
  );
}

const Collector = memo(function Collector({
  source,
  report,
}: {
  source: ActivitySource;
  report: Report;
}) {
  const items = source.useItems();

  useEffect(() => report(source.id, items), [source.id, items, report]);
  useEffect(() => () => report(source.id, []), [source.id, report]);

  return null;
});
