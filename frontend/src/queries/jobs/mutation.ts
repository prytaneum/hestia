import {
  type QueryKey,
  type UseMutationOptions,
  type UseMutationResult,
  useMutation,
} from '@tanstack/react-query';
import { useMemo, useState } from 'react';
import type { HestiaError, JobRun, ProvisionProgress } from '../../api';
import { useJobs } from './hooks';
import {
  type JobHandle,
  type JobMeta,
  type JobOutcome,
  startJob,
} from './store';
import type { Job } from './types';

export interface JobSpec<TData, TVariables, TProgress> {
  mutationKey: QueryKey;
  meta: (variables: TVariables) => JobMeta;
  run: (variables: TVariables, job: JobRun) => Promise<TData>;
  invalidates?: (variables: TVariables) => QueryKey[];
  notify?: {
    done?: (done: TData, variables: TVariables) => JobOutcome | null;
  };
  progress?: TProgress;
}

export type JobMutationOptions<TData, TVariables, TProgress> = Omit<
  UseMutationOptions<TData, HestiaError, TVariables>,
  'mutationFn'
> & {
  job: Pick<
    JobSpec<TData, TVariables, TProgress>,
    'meta' | 'run' | 'invalidates' | 'notify'
  >;
};

function start<TData, TVariables, TProgress>(
  spec: JobOptionsOf<TData, TVariables, TProgress>,
  variables: TVariables,
): JobHandle<TData> {
  return startJob<TData>(
    spec.meta(variables),
    (job) => spec.run(variables, job),
    {
      invalidates: spec.invalidates?.(variables),
      notify: (done) => spec.notify?.done?.(done, variables) ?? null,
      retry: () => void start(spec, variables).result.catch(() => undefined),
    },
  );
}

type JobOptionsOf<TData, TVariables, TProgress> = JobMutationOptions<
  TData,
  TVariables,
  TProgress
>['job'];

export function jobMutation<
  TData,
  TVariables = void,
  TProgress = ProvisionProgress,
>(
  spec: JobSpec<TData, TVariables, TProgress>,
): JobMutationOptions<TData, TVariables, TProgress> {
  return {
    mutationKey: spec.mutationKey,
    meta: { job: true },
    job: {
      meta: spec.meta,
      run: spec.run,
      invalidates: spec.invalidates,
      notify: spec.notify,
    },
  };
}

export function runJobMutation<TData, TVariables, TProgress>(
  options: JobMutationOptions<TData, TVariables, TProgress>,
  variables: TVariables,
): void {
  start(options.job, variables).result.catch(() => undefined);
}

export type JobMutationResult<TData, TVariables, TProgress> = UseMutationResult<
  TData,
  HestiaError,
  TVariables
> & {
  job: Job<TProgress> | null;
  progress: TProgress | null;
};

export function useJobMutation<TData, TVariables, TProgress>(
  options: JobMutationOptions<TData, TVariables, TProgress>,
): JobMutationResult<TData, TVariables, TProgress> {
  const [startedIds, setStartedIds] = useState<string[]>([]);
  const mutation = useMutation<TData, HestiaError, TVariables>({
    ...options,
    mutationFn: (variables) => {
      const handle = start(options.job, variables);
      setStartedIds((ids) => [...ids, handle.id]);
      return handle.result;
    },
  });
  const all = useJobs();
  const job = useMemo(() => {
    const mine = startedIds
      .map((id) => all.find((entry) => entry.id === id))
      .filter((entry): entry is Job => entry !== undefined);
    const running = mine.filter((entry) => entry.status === 'running');
    return (
      ((running.at(-1) ?? mine.at(-1)) as Job<TProgress> | undefined) ?? null
    );
  }, [all, startedIds]);
  return { ...mutation, job, progress: job?.progress ?? null };
}
