import type { Dispatch } from 'react';

import { type ContentKind, errorMessage, errorMessageFromInfo } from '@/api';
import { projectRef, selectionKey } from '@/features/content/lib';
import { entryContentMutations } from '@/queries/entry-content';
import { useJobDisplay, useJobMutation } from '@/queries/jobs';
import type { Target } from '../lib';
import type { WizardAction, WizardState } from './use-wizard';

export function useInstall({
  open,
  target,
  state,
  dispatch,
  kinds,
  needsWorlds,
  onInstalled,
}: {
  open: boolean;
  target: Target | null;
  state: WizardState;
  dispatch: Dispatch<WizardAction>;
  kinds: ContentKind[];
  needsWorlds: boolean;
  onInstalled: () => void;
}) {
  const { targetId, picked, files, versionIds, worlds } = state;
  const add = useJobMutation(
    entryContentMutations.add(target?.type ?? 'instance', targetId),
  );
  useJobDisplay(add.job, open, { ownsError: true });

  async function install() {
    if (!target) return;
    dispatch({ type: 'installStart' });
    try {
      // The wire spec is per-kind, so a mixed selection installs as one batch
      // per kind; failures aggregate across batches.
      const failures: string[] = [];
      for (const k of kinds) {
        const items = [
          ...picked
            .filter((p) => p.kind === k)
            .map((p) => ({
              project: projectRef(p),
              source: p.source,
              version: versionIds[selectionKey(p)] ?? '',
            })),
          ...files
            .filter((f) => f.kind === k)
            .map((f) => ({ path: f.path, source: f.track })),
        ];
        const done = await add.mutateAsync({
          kind: k,
          items,
          worlds: k === 'data_pack' && needsWorlds ? worlds : [],
        });
        failures.push(
          ...done.failures.map((f) => errorMessageFromInfo(f.error)),
        );
      }
      if (failures.length > 0) {
        dispatch({ type: 'installError', message: failures.join('; ') });
        return;
      }
      onInstalled();
    } catch (e) {
      dispatch({
        type: 'installError',
        message: errorMessage(e),
      });
    }
  }

  return { install, progress: add.progress ?? null };
}
