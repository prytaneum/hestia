import { m } from '@/paraglide/messages.js';
import { queryClient } from '../client';
import { keys } from '../keys';
import type { Job, JobEntry } from './store';

const msg = m as unknown as Record<
  string,
  (params?: Record<string, unknown>) => string
>;

export function entryName(subject: JobEntry | null): string | undefined {
  if (!subject) return undefined;
  const list = queryClient.getQueryData<{ id: string; name: string }[]>(
    subject.kind === 'server' ? keys.servers.list() : keys.instances.list(),
  );
  return list?.find((entry) => entry.id === subject.id)?.name;
}

export function jobTitle(job: Job, entryName?: string): string {
  const name =
    entryName ??
    (job.subject ? msg[`domain.entry_type.${job.subject.kind}`]() : '');
  return msg[`app.jobs.kind.${job.channel}`]?.({ name }) ?? job.channel;
}

export function jobVerb(job: Job): string {
  return msg[`app.jobs.verb.${job.channel}`]?.() ?? jobTitle(job);
}

export function subjectName(subject: JobEntry): string {
  return entryName(subject) ?? msg[`domain.entry_type.${subject.kind}`]();
}
