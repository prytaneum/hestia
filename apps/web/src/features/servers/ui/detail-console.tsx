import { Link } from '@tanstack/react-router';
import { useMemo, useState } from 'react';

import { SideCard } from '@/components/detail/side-card';
import { LogView } from '@/components/log-view';
import { SearchInput } from '@/components/search-input';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import { consoleRow } from '../model/console';
import { useConsole } from '../queries/console';
import type { ServerTabProps } from '../registry';
import { ConsoleInput } from './detail-console-input';

export function ConsoleCard({ server }: ServerTabProps) {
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
        <ConsoleOutput server={server} filter="" />
        <ConsoleInput server={server} />
      </div>
    </SideCard>
  );
}

export function ServerConsoleTab({ server }: ServerTabProps) {
  const [filter, setFilter] = useState('');

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <SearchInput
        value={filter}
        onChange={setFilter}
        placeholder={m['app.servers.console.filter']()}
        className="w-64"
      />
      <div className="flex min-h-0 flex-1 flex-col border border-border bg-card">
        <ConsoleOutput server={server} filter={filter} />
        <ConsoleInput server={server} />
      </div>
    </div>
  );
}

function ConsoleOutput({
  server,
  filter,
}: Pick<ServerTabProps, 'server'> & { filter: string }) {
  const { lines } = useConsole(server);
  const rows = useMemo(
    () => lines.map(consoleRow).filter((row) => matchesQuery(filter, row.text)),
    [lines, filter],
  );

  if (rows.length === 0) {
    return (
      <p className="m-auto px-3 text-center text-xs text-muted-foreground">
        {lines.length === 0
          ? m['app.servers.console.empty']()
          : m['app.servers.console.no_match']()}
      </p>
    );
  }

  return (
    <LogView
      aria-label={server.name}
      rows={rows}
      latestLabel={m['app.servers.console.latest']()}
      className="border-0 bg-transparent"
    />
  );
}
