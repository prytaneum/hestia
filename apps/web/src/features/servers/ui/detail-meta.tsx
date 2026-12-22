import { CheckIcon, CopyIcon } from '@phosphor-icons/react';

import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import { Button } from '@/components/ui/button';
import { useCopy } from '@/hooks/use-copy';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { serverAddress } from '../model/address';
import { memoryBytes } from '../model/memory';
import { useSoftwareName } from '../queries/software';

export function DetailMeta({
  server,
  remote,
}: {
  server: Server;
  remote: Remote;
}) {
  const { copied, copy } = useCopy();
  const software = useSoftwareName(server);
  const address = serverAddress(server, remote);
  const label = copied
    ? m['app.status.copied']()
    : m['app.servers.action.copy_address']();
  const parts = [
    [software, server.softwareVersion].filter(Boolean).join(' '),
    server.gameVersion,
    formatBytes(memoryBytes(server.memoryMax)),
    address,
  ];

  return (
    <span className="flex min-w-0 items-center gap-1">
      <span className="truncate">{parts.join(' · ')}</span>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={label}
        title={label}
        onClick={() => void copy(address)}
      >
        {copied ? <CheckIcon /> : <CopyIcon />}
      </Button>
    </span>
  );
}
