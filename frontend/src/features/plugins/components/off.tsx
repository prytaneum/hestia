import { PowerIcon } from '@phosphor-icons/react';
import { useMutation } from '@tanstack/react-query';
import { Empty } from '@/components/layout/empty';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, usePluginNamer } from '@/queries/plugin';

export function PluginOff({
  plugin,
  className,
}: {
  plugin: string;
  className?: string;
}) {
  const enable = useMutation(pluginMutations.enable(plugin));
  const nameOf = usePluginNamer();
  return (
    <Empty
      className={className}
      icon={PowerIcon}
      action={
        <Button
          variant="outline"
          disabled={enable.isPending}
          onClick={() => enable.mutate()}
        >
          {m['plugin.disabled.enable']()}
        </Button>
      }
    >
      {m['plugin.page.off']({ plugin: nameOf(plugin) })}
    </Empty>
  );
}
