import { useInstances } from '@/queries/instance';
import { type Job, jobTitle } from '@/queries/jobs';
import { useServers } from '@/queries/server';

/** Re-renders as the lists load, so a job adopted before them gains its entry's name. */
export function useJobTitle(): (job: Job) => string {
  const instances = useInstances().data;
  const servers = useServers().data;
  return (job) => {
    const { subject } = job;
    const entries =
      subject?.kind === 'instance'
        ? instances
        : subject?.kind === 'server'
          ? servers
          : undefined;
    const entry = entries?.find((candidate) => candidate.id === subject?.id);
    return jobTitle(job, entry?.name);
  };
}
