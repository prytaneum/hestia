import { useMutation } from '@tanstack/react-query';
import type { EntryKind } from '@/api';
import { entryIcon } from '@/components/display/icons';
import { Empty } from '@/components/layout/empty';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';
import { pluginMutations } from '@/queries/plugin';

const ROW = {
  server: { plugin: 'servers', text: m['plugin.disabled.row.servers'] },
  instance: { plugin: 'instances', text: m['plugin.disabled.row.instances'] },
} satisfies Record<EntryKind, { plugin: string; text: () => string }>;

export function DisabledKind({ kind }: { kind: EntryKind }) {
  const { plugin, text } = ROW[kind];
  const enable = useMutation(pluginMutations.enable(plugin));

  return (
    <Empty
      icon={entryIcon(kind)}
      className="h-auto py-10"
      action={
        <Button disabled={enable.isPending} onClick={() => enable.mutate()}>
          {m['plugin.disabled.enable']()}
        </Button>
      }
    >
      {text()}
    </Empty>
  );
}
