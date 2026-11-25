import { useMutation } from '@tanstack/react-query';
import { useId } from 'react';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { useDelayedSpinner } from '@/hooks/use-delayed-spinner';
import { m } from '@/paraglide/messages.js';
import { queryClient } from '@/queries/client';
import { configMutations } from '@/queries/config';
import { keys } from '@/queries/keys';
import { useDeveloperMode } from '../hooks';
import { PluginFault } from './fault';

const DEVELOPER_KEY = 'plugins.developer';

export function DeveloperSwitch() {
  const on = useDeveloperMode();
  const change = useMutation({
    ...configMutations.set(),
    meta: { notify: false },
    onSuccess: () =>
      queryClient.invalidateQueries({
        queryKey: keys.config.value(DEVELOPER_KEY),
      }),
  });
  const spinner = useDelayedSpinner(change.isPending);
  const labelId = useId();

  return (
    <span className="flex items-center gap-2">
      <span className="size-3.5">
        {spinner && (
          <Spinner
            aria-label={m['plugin.manager.pending']()}
            className="size-3.5 text-muted-foreground"
          />
        )}
      </span>
      <span id={labelId} className="text-xs text-muted-foreground">
        {m['plugin.manager.developer.label']()}
      </span>
      <Switch
        checked={on}
        disabled={change.isPending}
        aria-busy={change.isPending}
        aria-labelledby={labelId}
        onCheckedChange={(value) =>
          change.mutate({ key: DEVELOPER_KEY, value })
        }
      />
      <PluginFault error={change.error} />
    </span>
  );
}
