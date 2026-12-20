import { DownloadSimpleIcon } from '@phosphor-icons/react';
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
import { ActivityRow } from './activity-menu-row';

type Report = (id: string, items: ActivityItem[]) => void;

export function ActivityMenu() {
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
  const label = m['app.activity.title']();

  return (
    <>
      {sources.map((source) => (
        <Collector key={source.id} source={source} report={report} />
      ))}
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger
          render={
            <button
              type="button"
              aria-label={label}
              title={label}
              className="relative flex aspect-square h-full items-center justify-center text-muted-foreground transition-colors outline-none hover:bg-muted hover:text-foreground focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset"
            />
          }
        >
          {items.length > 0 ? (
            <>
              <Spinner />
              <span className="absolute top-2.5 right-2 min-w-4 bg-ember px-1 text-center text-[10px] leading-4 text-ember-foreground tabular-nums">
                {items.length}
              </span>
            </>
          ) : (
            <DownloadSimpleIcon className="size-4" />
          )}
        </PopoverTrigger>
        <PopoverContent align="end" className="w-80">
          <PopoverHeader>
            <PopoverTitle>{label}</PopoverTitle>
          </PopoverHeader>
          {items.length === 0 ? (
            <p className="text-muted-foreground">{m['app.activity.empty']()}</p>
          ) : (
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
          )}
        </PopoverContent>
      </Popover>
    </>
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
