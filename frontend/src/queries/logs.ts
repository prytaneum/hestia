import type { UseQueryResult } from '@tanstack/react-query';
import { useMemo, useRef, useState } from 'react';
import type { HestiaError, ProcessLogLine } from '../api';
import { useDaemonEvent } from './core/events';

export interface LogsOptions {
  tail?: number;
  follow?: boolean;
  limit?: number;
}

export type LogsResult = UseQueryResult<ProcessLogLine[], HestiaError> & {
  lines: ProcessLogLine[];
};

export function useFollowedLogs(
  query: UseQueryResult<ProcessLogLine[], HestiaError>,
  matches: ((processId: string) => boolean) | null,
  limit = 1000,
): LogsResult {
  const [live, setLive] = useState<ProcessLogLine[]>([]);
  const matchesRef = useRef(matches);
  matchesRef.current = matches;
  const following = matches !== null;

  const [seenFetchAt, setSeenFetchAt] = useState(query.dataUpdatedAt);
  if (seenFetchAt !== query.dataUpdatedAt) {
    setSeenFetchAt(query.dataUpdatedAt);
    if (!following) setLive([]);
  }

  // A new process writes a fresh log (the game rotates `latest.log` at
  // startup), so the accumulated buffer belongs to the run that just ended:
  // drop it and let the refetched tail be the new run's history.
  useDaemonEvent('process.started', (payload) => {
    if (matchesRef.current?.(payload.id)) setLive([]);
  });

  useDaemonEvent('process.output', (payload) => {
    if (!matchesRef.current?.(payload.id) || payload.lines.length === 0) return;
    setLive((lines) => {
      const merged = [...lines, ...payload.lines];
      return merged.length > limit
        ? merged.slice(merged.length - limit)
        : merged;
    });
  });

  const lines = useMemo(() => {
    const base = query.data ?? [];
    const tail = following ? dropLeadingOverlap(base, live) : live;
    return [...base, ...tail];
  }, [query.data, live, following]);
  return { ...query, lines };
}

function dropLeadingOverlap(
  base: ProcessLogLine[],
  live: ProcessLogLine[],
): ProcessLogLine[] {
  const max = Math.min(base.length, live.length);
  for (let k = max; k > 0; k--) {
    let match = true;
    for (let i = 0; i < k; i++) {
      const b = base[base.length - k + i];
      const l = live[i];
      if (b.offset !== l.offset || b.line !== l.line || b.stream !== l.stream) {
        match = false;
        break;
      }
    }
    if (match) return live.slice(k);
  }
  return live;
}
