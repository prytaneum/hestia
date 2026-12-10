import {
  useIsMutating,
  useMutation,
  useMutationState,
} from '@tanstack/react-query';
import { useId, useState } from 'react';
import type { PluginInfo } from '@/api';
import { useDelayedSpinner } from '@/hooks/use-delayed-spinner';
import { keys } from '@/queries/core/keys';
import { pluginMutations } from '@/queries/plugin';
import { requiredDependents } from '../lib';

const SWITCH_VERBS = new Set(['enable', 'disable', 'remove']);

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

  const filters = {
    mutationKey: keys.plugins.detail(plugin.id),
    predicate: (call: { options: { mutationKey?: readonly unknown[] } }) =>
      SWITCH_VERBS.has(String(call.options.mutationKey?.at(-1))),
  };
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
