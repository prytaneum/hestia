import { emit } from '@tauri-apps/api/event';

import type { JobState, JobSubject, Jobs, Topics } from '@/api';
import { CONNECTION_CHANNEL, EVENT_CHANNEL } from '@/api/core/events';

export function publish<T extends keyof Topics>(
  topic: T,
  payload: Topics[T],
): void {
  void emit(EVENT_CHANNEL, { topic, payload });
}

export function publishJob<K extends keyof Jobs>(
  id: string,
  channel: K,
  state: JobState<Jobs[K]['progress'], Jobs[K]['done']>,
  subject?: JobSubject,
): void {
  void emit(EVENT_CHANNEL, {
    topic: 'job',
    payload: { id, channel, subject, ...state },
  });
}

export function connection(state: 'connected' | 'disconnected'): void {
  void emit(CONNECTION_CHANNEL, state);
}
