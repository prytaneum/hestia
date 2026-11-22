import { PlugsIcon, WarningCircleIcon } from '@phosphor-icons/react';
import { useMutation, useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import type { PluginInfo } from '@/api';
import { DetailHero } from '@/components/detail-hero';
import { Empty } from '@/components/empty';
import { Stat } from '@/components/page';
import { Bone } from '@/components/skeleton';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import { PluginBadges } from './badges';
import { PluginFault } from './fault';
import { PluginSwitch, usePluginSwitch } from './switch';

export function PluginDetailPage({ id }: { id: string }) {
  const { data, isPending } = useQuery(pluginQueries.list());
  const plugin = data?.find((candidate) => candidate.id === id);

  if (isPending) {
    return (
      <div className="space-y-4 p-6">
        <Bone className="h-8 w-64" />
        <Bone className="h-40" />
      </div>
    );
  }

  if (!plugin) {
    return (
      <div className="p-6">
        <Empty icon={WarningCircleIcon}>{m['plugin.manager.missing']()}</Empty>
      </div>
    );
  }

  return <PluginDetail plugin={plugin} />;
}

function PluginDetail({ plugin }: { plugin: PluginInfo }) {
  const navigate = useNavigate();
  const state = usePluginSwitch(plugin);
  const remove = useMutation({
    ...pluginMutations.remove(plugin.id),
    meta: { notify: false },
  });
  const name = plugin.name || plugin.id;
  const none = m['plugin.manager.detail.none']();

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        parentLabel={m['plugin.manager.title']()}
        parentTo="/plugins"
        icon={PlugsIcon}
        name={name}
        badges={<PluginBadges plugin={plugin} />}
        actions={
          <>
            {plugin.kind === 'wasm' && (
              <ConfirmDialog
                destructive
                trigger={
                  <Button
                    variant="outline"
                    disabled={remove.isPending || state.pending}
                  >
                    {m['plugin.manager.remove.action']()}
                  </Button>
                }
                title={m['plugin.manager.remove.title']({ name })}
                description={m['plugin.manager.remove.description']()}
                confirmLabel={m['plugin.manager.remove.action']()}
                onConfirm={() =>
                  remove.mutate(undefined, {
                    onSuccess: () => navigate({ to: '/plugins' }),
                  })
                }
              />
            )}
            <PluginSwitch plugin={plugin} state={state} />
          </>
        }
      />
      <div className="min-h-0 flex-1 space-y-4 overflow-y-auto p-5">
        <PluginFault error={state.error} id={state.errorId} />
        <PluginFault error={remove.error} />
        <div className="max-w-xl divide-y divide-border border border-border px-4">
          <Stat label={m['plugin.manager.detail.id']()} value={plugin.id} />
          <Stat
            label={m['plugin.manager.detail.provides']()}
            value={plugin.provides ?? none}
          />
          <Stat
            label={m['plugin.manager.detail.requires']()}
            value={plugin.requires.join(', ') || none}
          />
        </div>
      </div>
    </div>
  );
}
