import {
  useIsMutating,
  useMutation,
  useMutationState,
} from '@tanstack/react-query';
import { useId, useState } from 'react';
import type { PluginInfo } from '@/api';
import { useDelayedSpinner } from '@/hooks/use-delayed-spinner';
import { keys } from '@/queries/keys';
import { pluginMutations } from '@/queries/plugin';
import { requiredDependents } from '../lib';

/**
 * The on/off state of one plugin. It is pending, not optimistic: the switch
 * stays at the daemon's state, disabled, until the daemon answers and the list
 * refetches. Pending and the last refusal come from the mutation cache, so a
 * row and the detail page agree and a refusal outlives the row that sent it.
 * A disable that would also turn off other plugins asks first (`dependents`)
 * and resends with `cascade`.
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
  const [seen, setSeen] = useState({ state: plugin.state, at: 0 });
  if (seen.state !== plugin.state) {
    setSeen({ state: plugin.state, at: Date.now() });
  }
  const errorId = useId();

  const filters = { mutationKey: [...keys.plugins.all, plugin.id] };
  const pending = useIsMutating(filters) > 0;
  const last = useMutationState({
    filters,
    select: (call) => ({
      ...call.state,
      verb: call.options.mutationKey?.at(-1),
    }),
  })
    .filter((call) => call.status === 'success' || call.status === 'error')
    .sort((a, b) => a.submittedAt - b.submittedAt)
    .at(-1);
  const failure =
    last?.status === 'error' && last.submittedAt >= seen.at ? last.error : null;
  const asksToCascade = last?.verb === 'disable' && requiredDependents(failure);
  const on = plugin.state !== 'disabled';

  return {
    on,
    pending,
    spinner: useDelayedSpinner(pending),
    error: asksToCascade ? null : failure,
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
