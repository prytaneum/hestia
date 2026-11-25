import { useMutation, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import type { EntryScope, PluginUpdate, UpdateInspection } from '@/api';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import { PluginFault } from '../components';
import { GrantReview } from '../review';

export function UpdateRow({
  update,
  offline,
}: {
  update: PluginUpdate;
  offline: boolean;
}) {
  const plugin = useQuery(pluginQueries.list()).data?.find(
    ({ id }) => id === update.id,
  );
  const inspect = useMutation({
    ...pluginMutations.inspectUpdate(),
    meta: { notify: false },
  });
  const apply = useMutation({
    ...pluginMutations.applyUpdate(),
    meta: { notify: false },
  });
  const [found, setFound] = useState<UpdateInspection>();
  const name = plugin?.name || update.id;
  const busy = inspect.isPending || apply.isPending;

  const run = (inspected: UpdateInspection, entries?: EntryScope) =>
    apply.mutate({
      id: update.id,
      approvalDigest: inspected.inspection.approvalDigest,
      entries,
    });

  return (
    <li className="flex items-center gap-4 px-4 py-3">
      <div className="min-w-0 flex-1 space-y-0.5">
        <p className="truncate text-sm font-medium">{name}</p>
        <p className="truncate font-mono text-xs text-muted-foreground">
          {update.id} · {update.repository}
        </p>
        <PluginFault error={inspect.error ?? apply.error} />
      </div>
      <p className="font-mono text-xs text-muted-foreground">
        {m['plugin.manager.updates.versions']({
          installed: update.installed,
          available: update.available,
        })}
      </p>
      <Button
        size="sm"
        disabled={busy || offline}
        onClick={() => {
          apply.reset();
          inspect.mutate(update.id, { onSuccess: setFound });
        }}
      >
        {busy ? <Spinner /> : m['plugin.manager.updates.action']()}
      </Button>
      {found && !found.widened && (
        <ConfirmDialog
          open
          onOpenChange={(open) => !open && setFound(undefined)}
          title={m['plugin.manager.updates.confirm.title']({ name })}
          description={`${m['plugin.manager.updates.confirm.description']({
            installed: found.installed,
            available: found.inspection.version,
          })}${
            found.added.newOptional.length > 0
              ? ` ${m['plugin.manager.updates.review.declined']()}`
              : ''
          }`}
          confirmLabel={m['plugin.manager.updates.review.apply']()}
          onConfirm={() => run(found)}
        />
      )}
      {found?.widened && (
        <GrantReview
          inspection={found.inspection}
          update={{
            installed: found.installed,
            added: found.added,
            entries: plugin?.entries,
            onApply: (entries) => run(found, entries),
          }}
          pending={apply.isPending}
          error={apply.error}
          onClose={() => setFound(undefined)}
        />
      )}
    </li>
  );
}
