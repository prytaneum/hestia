import { FileTextIcon } from '@phosphor-icons/react';
import { useMemo, useState } from 'react';

import type { Instance, LogLevel, LogLine } from '@/api/instance';
import { EmptyState } from '@/components/empty-state';
import { type LogRow, LogView } from '@/components/log-view';
import { SearchInput } from '@/components/search-input';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import { useInstanceLogs } from '../queries/session';

const levelClass: Partial<Record<LogLevel, string>> = {
  warn: 'text-amber-500',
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
