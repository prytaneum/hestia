import { useMutation } from '@tanstack/react-query';
import type { EntryScope, PluginInfo } from '@/api';
import { m } from '@/paraglide/messages.js';
import { pluginMutations } from '@/queries/plugin';
import { EntryPicker } from './entry-picker';
import { PluginFault } from './fault';

export function PluginEntries({
  plugin,
  scope,
}: {
  plugin: PluginInfo;
  scope: EntryScope;
}) {
  const change = useMutation({
    ...pluginMutations.setEntries(plugin.id),
    meta: { notify: false },
  });

  return (
    <section className="max-w-xl space-y-2">
      <h2 className="font-heading text-xs font-semibold">
        {m['plugin.manager.grant.entries.title']()}
      </h2>
      <p className="text-xs text-muted-foreground">
        {m['plugin.manager.grant.entries.description']()}
      </p>
      <EntryPicker
        scope={scope}
        disabled={change.isPending}
        onChange={(next) => change.mutate(next)}
      />
      <PluginFault error={change.error} />
    </section>
  );
}
