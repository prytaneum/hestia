import { useMutation } from '@tanstack/react-query';
import { useId } from 'react';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { useDelayedSpinner } from '@/hooks/use-delayed-spinner';
import { m } from '@/paraglide/messages.js';
import { configMutations } from '@/queries/config';
import { useDeveloperMode } from '../hooks';

export function DeveloperSwitch() {
  const on = useDeveloperMode();
  const change = useMutation(configMutations.set());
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
          change.mutate({ key: 'plugins.developer', value })
        }
      />
    </span>
  );
}
