import { Link } from '@tanstack/react-router';
import { useMemo } from 'react';

import type { Instance, LogLevel, LogLine } from '@/api/instance';
import { SideCard } from '@/components/detail/side-card';
import { LogView } from '@/components/log/log-view';
import { LogViewer } from '@/components/log/log-viewer';
import type { LogRow } from '@/lib/log-lines';
import { m } from '@/paraglide/messages.js';

import { useInstanceLogs } from '../queries/session';

const levels: Partial<Record<LogLevel, LogRow['level']>> = {
  warn: 'warn',
  error: 'error',
  fatal: 'error',
};

const timeFormat = new Intl.DateTimeFormat(undefined, {
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
  hour12: false,
});

function toRow(line: LogLine, id: number): LogRow {
  const time = line.time !== null ? `[${timeFormat.format(line.time)}] ` : '';
  const source = line.thread
    ? `[${line.thread}${line.level ? `/${line.level.toUpperCase()}` : ''}]: `
    : '';
  const lead = time + source;
  return {
    id,
    text: lead + line.message,
    level: line.level
      ? (levels[line.level] ?? 'info')
      : line.stream === 'stderr'
        ? 'error'
        : 'info',
    entry: id,
    lead: lead.length,
  };
}

function useLogRows(id: string): LogRow[] {
  const lines = useInstanceLogs(id).data;
  return useMemo(() => lines?.map(toRow) ?? [], [lines]);
}

export function LogCard({ instance }: { instance: Instance }) {
  const rows = useLogRows(instance.id);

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
          <LogView label={instance.name} rows={rows} className="text-[11px]" />
        )}
      </div>
    </SideCard>
  );
}

export function LogsTab({ instance }: { instance: Instance }) {
  const rows = useLogRows(instance.id);

  return (
    <LogViewer
      label={instance.name}
      searchLabel={m['app.instances.logs.search']()}
      rows={rows}
      empty={m['app.instances.logs.empty']()}
    />
  );
}
