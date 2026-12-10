import { useEffect, useMemo, useSyncExternalStore } from 'react';
import type { EntryKind } from '../../api';
import { backgroundJob, foregroundJob, getJobs, subscribe } from './store';
import type { Job } from './types';

export function useJobs(): Job[] {
  return useSyncExternalStore(subscribe, getJobs);
}

export function useEntryJobs(kind: EntryKind, id: string): Job[] {
  const all = useJobs();
  return useMemo(
    () =>
      all.filter((job) => job.subject?.kind === kind && job.subject.id === id),
    [all, kind, id],
  );
}

export function useBusyJob(kind: EntryKind, id: string): Job | null {
  return useSyncExternalStore(
    subscribe,
    () =>
      getJobs().find(
        (job) =>
          job.status === 'running' &&
          job.channel !== 'instance.launch' &&
          job.subject?.kind === kind &&
          job.subject.id === id,
      ) ?? null,
  );
}

const isRunningLaunch = (job: Job): boolean =>
  job.status === 'running' && job.channel === 'instance.launch';

export function useLaunchJob(instanceId: string): Job | null {
  return useSyncExternalStore(
    subscribe,
    () =>
      getJobs().find(
        (job) => isRunningLaunch(job) && job.subject?.id === instanceId,
      ) ?? null,
  );
}

export function useRunningLaunchIds(): string[] {
  const key = useSyncExternalStore(subscribe, () =>
    getJobs()
      .filter(isRunningLaunch)
      .map((job) => job.id)
      .join(','),
  );
  return useMemo(() => (key ? key.split(',') : []), [key]);
}

export function useIsLaunching(): (id: string, target?: string) => boolean {
  const key = useSyncExternalStore(subscribe, () =>
    JSON.stringify(
      getJobs()
        .filter(isRunningLaunch)
        .map((job) => [job.subject?.id, job.target]),
    ),
  );
  return useMemo(() => {
    const launching = JSON.parse(key) as [string, string | null][];
    return (id, target) =>
      launching.some(
        ([launchId, joined]) =>
          launchId === id && (target === undefined || joined === target),
      );
  }, [key]);
}

export function useJobDisplay(
  job: Job | null,
  shown: boolean,
  { ownsError = false }: { ownsError?: boolean } = {},
): void {
  const id = shown && job?.status === 'running' ? job.id : null;
  useEffect(() => {
    if (!id) return;
    foregroundJob(id, ownsError);
    return () => backgroundJob(id);
  }, [id, ownsError]);
}
