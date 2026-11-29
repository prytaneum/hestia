import type { InstanceInfo, ProcessInfo } from '@/api';
import { getLocale } from '@/paraglide/runtime.js';

export function runningSessions(instance: InstanceInfo): ProcessInfo[] {
  return (instance.sessions ?? [])
    .filter((session) => session.state === 'running')
    .sort((a, b) => a.startedUnix - b.startedUnix);
}

export function sessionStart(session: ProcessInfo): string {
  return new Date(session.startedUnix * 1000).toLocaleTimeString(getLocale(), {
    hour: '2-digit',
    minute: '2-digit',
  });
}
