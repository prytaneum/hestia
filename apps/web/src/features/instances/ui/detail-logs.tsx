import { FileTextIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import { useMemo, useState } from 'react';

import type { Instance, LogLevel, LogLine } from '@/api/instance';
import { SideCard } from '@/components/detail/side-card';
import { EmptyState } from '@/components/empty-state';
import { type LogRow, LogView } from '@/components/log-view';
import { SearchInput } from '@/components/search-input';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import { useInstanceLogs } from '../queries/session';

const levelClass: Partial<Record<LogLevel, string>> = {
  warn: 'text-warning',
  error: 'text-destructive',
  fatal: 'font-semibold text-destructive',
};

const timeFormat = new Intl.DateTimeFormat(undefined, {
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
  hour12: false,
});

function toRow(line: LogLine): LogRow {
  const time = line.time !== null ? `[${timeFormat.format(line.time)}] ` : '';
  const source = line.thread
    ? `[${line.thread}${line.level ? `/${line.level.toUpperCase()}` : ''}]: `
    : '';
  return {
    text: `${time}${source}${line.message}`,
    className: line.level
      ? levelClass[line.level]
      : line.stream === 'stderr'
        ? 'text-destructive/90'
        : undefined,
  };
}

export function LogCard({ instance }: { instance: Instance }) {
  const lines = useInstanceLogs(instance.id).data ?? [];
  const rows = useMemo(() => lines.map(toRow), [lines]);

  return (
    <SideCard
      title={m['app.instances.tabs.logs']()}
      action={
        <Link
          to="/instances/$instanceId"
          params={{ instanceId: instance.id }}
          search={{ tab: 'logs' }}
          className="hover:text-foreground"
        >
          {m['app.instances.logs.open']()}
        </Link>
      }
      className="flex min-h-48 flex-1 flex-col"
      contentClassName="relative flex-1 p-0"
    >
      <div className="absolute inset-0 flex flex-col">
        {rows.length === 0 ? (
          <p className="m-auto px-3 text-center text-xs text-muted-foreground">
            {m['app.instances.logs.empty']()}
          </p>
        ) : (
          <LogView
            aria-label={instance.name}
            rows={rows}
            latestLabel={m['app.instances.logs.latest']()}
            className="border-0 bg-transparent"
          />
        )}
      </div>
    </SideCard>
  );
}

export function LogsTab({ instance }: { instance: Instance }) {
  const lines = useInstanceLogs(instance.id).data ?? [];
  const [filter, setFilter] = useState('');

  const rows = useMemo(
    () => lines.map(toRow).filter((row) => matchesQuery(filter, row.text)),
    [lines, filter],
  );

  if (lines.length === 0) {
    return (
      <EmptyState
        className="h-full"
        icon={<FileTextIcon />}
        description={m['app.instances.logs.empty']()}
      />
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <SearchInput
        value={filter}
        onChange={setFilter}
        placeholder={m['app.instances.logs.filter']()}
        className="w-64"
      />
      {rows.length === 0 ? (
        <p className="py-6 text-center text-xs text-muted-foreground">
          {m['app.instances.logs.no_match']()}
        </p>
      ) : (
        <LogView
          aria-label={instance.name}
          rows={rows}
          latestLabel={m['app.instances.logs.latest']()}
        />
      )}
    </div>
  );
}
