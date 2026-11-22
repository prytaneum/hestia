import { useMutation } from '@tanstack/react-query';
import { useId, useState } from 'react';
import type { PluginInfo } from '@/api';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, usePluginNamer } from '@/queries/plugin';
import { requiredDependents } from './cascade';

/**
 * The on/off state of one plugin. It is pending, not optimistic: the switch
 * stays at the daemon's state, disabled, until the daemon answers, and a
 * refusal leaves it there with `error` to show. A disable that would also turn
 * off other plugins asks first (`dependents`) and resends with `cascade`.
 */
export function usePluginSwitch(plugin: PluginInfo) {
  const enable = useMutation({
    ...pluginMutations.enable(plugin.id),
    meta: { notify: false },
  });
  const disable = useMutation({
    ...pluginMutations.disable(plugin.id),
    meta: { notify: false },
  });
  const [dependents, setDependents] = useState<string[]>();
  const errorId = useId();
  const on = plugin.state === 'enabled';
  const failure = enable.error ?? disable.error;

  return {
    on,
    pending: enable.isPending || disable.isPending,
    error: requiredDependents(failure) ? null : failure,
    errorId,
    dependents,
    toggle: () =>
      on
        ? disable.mutate(
            { cascade: false },
            { onError: (error) => setDependents(requiredDependents(error)) },
          )
        : enable.mutate(),
    confirmCascade: () => {
      setDependents(undefined);
      disable.mutate({ cascade: true });
    },
    dismissCascade: () => setDependents(undefined),
  };
}

export type PluginSwitchState = ReturnType<typeof usePluginSwitch>;

export function PluginSwitch({
  plugin,
  state,
}: {
  plugin: PluginInfo;
  state: PluginSwitchState;
}) {
  const nameOf = usePluginNamer();
  const { on, pending, error, errorId, dependents } = state;
  const name = plugin.name || plugin.id;

  return (
    <>
      <span className="flex items-center gap-2">
        {pending && (
          <Spinner
            aria-label={m['plugin.manager.pending']()}
            className="size-3.5 text-muted-foreground"
          />
        )}
        <Switch
          checked={on}
          disabled={pending}
          aria-busy={pending}
          aria-invalid={error != null}
          aria-describedby={error ? errorId : undefined}
          aria-label={
            on
              ? m['plugin.manager.switch.turn_off']({ name })
              : m['plugin.manager.switch.turn_on']({ name })
          }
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
