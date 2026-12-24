import { useId } from 'react';

import type { InspectedServer } from '@/api/server';
import { Stat } from '@/components/detail/stat';
import { Checkbox } from '@/components/ui/checkbox';
import { remoteHost, remoteLabel } from '@/features/daemon';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { EULA_URL } from '../model/create-form';
import { memoryBytes } from '../model/memory';
import { type PackChoice, packDownload, packLabel } from '../model/pack';
import type { CreatePlan } from '../queries/create-plan';

export function ReviewStep({
  plan,
  pack,
  files,
  port,
  eula,
  onEula,
}: {
  plan: CreatePlan;
  pack?: PackChoice | null;
  files?: InspectedServer;
  port: string;
  eula: boolean;
  onEula: (accepted: boolean) => void;
}) {
  const id = useId();
  const { software, softwareVersion, gameVersion, memoryMax } = plan;
  const remote = plan.remotes.find(({ name }) => name === plan.remote);

  return (
    <>
      <div className="divide-y divide-border border border-border px-3 py-1">
        {files && (
          <Stat
            label={m['app.servers.create.step.files']()}
            value={m['app.servers.import.files_from']({
              size: formatBytes(files.size),
              name: files.name,
            })}
          />
        )}
        {pack && (
          <Stat
            label={m['app.servers.create.modpack']()}
            value={packLabel(pack)}
          />
        )}
        {pack && (
          <Stat
            label={m['app.servers.pack.download']()}
            value={packDownload(pack)}
          />
        )}
        {software && (
          <Stat
            label={m['app.servers.overview.software']()}
            value={[software.name, !pack && softwareVersion]
              .filter(Boolean)
              .join(' ')}
          />
        )}
        <Stat
          label={m['app.servers.overview.version']()}
          value={pack?.gameVersion ?? gameVersion}
        />
        {remote && (
          <Stat
            label={m['app.servers.overview.runs_on']()}
            value={remoteLabel(remote)}
          />
        )}
        <Stat
          label={m['app.servers.overview.memory']()}
          value={formatBytes(memoryBytes(memoryMax))}
        />
        {remote && (
          <Stat
            label={m['app.servers.overview.address']()}
            value={
              port.trim()
                ? `${remoteHost(remote)}:${port.trim()}`
                : m['app.servers.create.address_auto']({
                    host: remoteHost(remote),
                  })
            }
          />
        )}
      </div>
      <div className="flex items-center gap-2 text-xs">
        <Checkbox
          id={id}
          checked={eula}
          onCheckedChange={(checked) => onEula(checked === true)}
        />
        <span>
          <label htmlFor={id}>{m['app.servers.create.eula_accept']()}</label>{' '}
          <a
            href={EULA_URL}
            target="_blank"
            rel="noreferrer"
            className="underline underline-offset-3 hover:text-ember"
          >
            {m['app.servers.create.eula_link']()}
          </a>
        </span>
      </div>
      <p className="text-xs text-muted-foreground">
        {files
          ? m['app.servers.import.note']()
          : pack
            ? m['app.servers.create.modpack_note']()
            : m['app.servers.create.download_note']()}
      </p>
    </>
  );
}
