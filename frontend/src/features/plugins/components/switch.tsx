import { useId } from 'react';
import type { PluginInfo } from '@/api';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';
import { usePluginNamer } from '@/queries/plugin';
import type { PluginSwitchState } from '../hooks';

export function PluginSwitch({
  plugin,
  state,
  labelled = false,
}: {
  plugin: PluginInfo;
  state: PluginSwitchState;
  labelled?: boolean;
}) {
  const nameOf = usePluginNamer();
  const labelId = useId();
  const { on, pending, spinner, error, errorId, dependents } = state;
  const name = plugin.name || plugin.id;

  return (
    <>
      <span className="flex items-center gap-2">
        <span className="size-3.5">
          {spinner && (
            <Spinner
              aria-label={m['plugin.manager.pending']()}
              className="size-3.5 text-muted-foreground"
            />
          )}
        </span>
        {labelled && (
          <span id={labelId} className="text-xs text-muted-foreground">
            {m['plugin.manager.switch.label']()}
          </span>
        )}
        <Switch
          checked={on}
          disabled={pending}
          aria-busy={pending}
          aria-describedby={error ? errorId : undefined}
          aria-label={labelled ? undefined : name}
          aria-labelledby={labelled ? labelId : undefined}
          onCheckedChange={state.toggle}
        />
      </span>
      <ConfirmDialog
        destructive
        open={dependents !== undefined}
        onOpenChange={(open) => !open && state.dismissCascade()}
        title={m['plugin.manager.cascade.title']({ name })}
        description={m['plugin.manager.cascade.description']({
          name,
          dependents: (dependents ?? []).map(nameOf).join(', '),
        })}
        confirmLabel={m['plugin.manager.cascade.confirm']()}
        onConfirm={state.confirmCascade}
      />
    </>
  );
}
