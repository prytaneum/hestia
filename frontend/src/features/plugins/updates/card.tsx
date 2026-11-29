import { ArrowCircleUpIcon, PlugsIcon } from '@phosphor-icons/react';
import { useMutation, useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import {
  type EntryScope,
  errorMessage,
  type PluginUpdate,
  type UpdateInspection,
} from '@/api';
import { ListingCard } from '@/components/listing-card';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import { CardAction } from '../components';
import { usePluginIcon } from '../hooks';
import { GrantReview } from '../review';

export function UpdateCard({
  update,
  offline,
}: {
  update: PluginUpdate;
  offline: boolean;
}) {
  const plugin = useQuery(pluginQueries.list()).data?.find(
    ({ id }) => id === update.id,
  );
  const icon = usePluginIcon(plugin);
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
  const fault = inspect.error ?? apply.error;

  const run = (inspected: UpdateInspection, entries?: EntryScope) =>
    apply.mutate({
      id: update.id,
      approvalDigest: inspected.inspection.approvalDigest,
      entries,
    });

  return (
    <>
      <Link
        to="/plugins/installed/$id"
        params={{ id: update.id }}
        search={{}}
        className="group block outline-none focus-visible:ring-1 focus-visible:ring-ring"
      >
        <ListingCard
          icon={PlugsIcon}
          image={icon}
          title={name}
          description={plugin?.summary || update.id}
          problem={fault ? errorMessage(fault) : undefined}
          meta={
            <>
              <span className="font-mono">
                {m['plugin.manager.updates.versions']({
                  installed: update.installed,
                  available: update.available,
                })}
              </span>
              <span className="truncate">{update.repository}</span>
            </>
          }
          action={
            <CardAction>
              <Button
                size="xs"
                variant="outline"
                data-icon="inline-start"
                disabled={busy || offline}
                onClick={() => {
                  apply.reset();
                  inspect.mutate(update.id, { onSuccess: setFound });
                }}
              >
                {busy ? <Spinner /> : <ArrowCircleUpIcon />}
                {m['plugin.manager.updates.action']()}
              </Button>
            </CardAction>
          }
        />
      </Link>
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
    </>
  );
}
