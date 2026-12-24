import { Link } from '@tanstack/react-router';
import { useMemo } from 'react';

import type { Server } from '@/api/server';
import { SideCard } from '@/components/detail/side-card';
import { ErrorText } from '@/components/error-text';
import { LogView } from '@/components/log/log-view';
import { LogViewer } from '@/components/log/log-viewer';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import { consoleRows, logRows } from '../model/console';
import { logSource } from '../model/log-files';
import { useConsole } from '../queries/console';
import { useLogFiles, useLogText } from '../queries/logs';
import type { ServerTabProps } from '../registry';
import { logStore, useSelectedLog } from '../store';
import { ConsoleInput } from './detail-console-input';

function useConsoleRows(server: Server) {
  const { lines } = useConsole(server);
  return useMemo(() => consoleRows(lines), [lines]);
}

export function ConsoleCard({ server }: ServerTabProps) {
  const rows = useConsoleRows(server);

  return (
    <SideCard
      title={m['app.servers.tabs.console']()}
      action={
        <Link
          to="/servers/$remote/$serverId"
          params={{ remote: server.remote, serverId: server.id }}
          search={{ tab: 'console' }}
          className="hover:text-foreground"
        >
          {m['app.servers.console.open']()}
        </Link>
      }
      className="flex min-h-64 flex-1 flex-col"
      contentClassName="relative flex-1 p-0"
    >
      <div className="absolute inset-0 flex flex-col">
        {rows.length > 0 ? (
          <LogView label={server.name} rows={rows} className="text-[11px]" />
        ) : (
          <p className="m-auto px-3 text-center text-xs text-muted-foreground">
            {m['app.servers.console.empty']()}
          </p>
        )}
        <ConsoleInput server={server} />
      </div>
    </SideCard>
  );
}

export function ServerConsoleTab({ server, remote }: ServerTabProps) {
  const selected = useSelectedLog(server);
  const live = useConsoleRows(server);
  const files = useLogFiles(server, remote.state === 'connected').data;
  const past = useLogText(server, selected);
  const sources = useMemo(() => files?.map(logSource), [files]);
  const pastRows = useMemo(() => logRows(past.data?.lines ?? []), [past.data]);

  return (
    <LogViewer
      label={server.name}
      searchLabel={m['app.servers.console.search']()}
      rows={selected ? pastRows : live}
      truncated={past.data?.truncated}
      empty={
        !selected ? (
          m['app.servers.console.empty']()
        ) : past.error ? (
          <ErrorText error={past.error} />
        ) : (
          past.isPending && <Spinner />
        )
      }
      sources={sources}
      selected={selected}
      onSelect={(path) => logStore.actions.select(server, path)}
      footer={(toEnd) => <ConsoleInput server={server} onSent={toEnd} />}
    />
  );
}
