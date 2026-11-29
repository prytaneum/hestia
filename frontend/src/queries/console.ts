import { useCallback, useMemo, useSyncExternalStore } from 'react';
import type { ProcessLogLine } from '../api';

export interface ConsoleEntry {
  kind: 'echo' | 'reply' | 'error';
  text: string;
  after: ProcessLogLine | null;
}

function indexAfter(lines: ProcessLogLine[], anchor: ProcessLogLine): number {
  for (let at = lines.length - 1; at >= 0; at--) {
    const line = lines[at];
    if (line.offset === anchor.offset && line.line === anchor.line) {
      return at + 1;
    }
  }
  return 0;
}

export function interleaveConsole(
  lines: ProcessLogLine[],
  entries: ConsoleEntry[],
): (ProcessLogLine | ConsoleEntry)[] {
  const slots = new Map<number, ConsoleEntry[]>();
  let floor = 0;
  let placed = false;
  for (const entry of entries) {
    const found = entry.after === null ? 0 : indexAfter(lines, entry.after);
    if (entry.after !== null && found === 0 && !placed) continue;
    floor = Math.max(found, floor);
    placed = true;
    slots.set(floor, [...(slots.get(floor) ?? []), entry]);
  }

  const merged: (ProcessLogLine | ConsoleEntry)[] = [];
  for (let at = 0; at <= lines.length; at++) {
    merged.push(...(slots.get(at) ?? []));
    if (at < lines.length) merged.push(lines[at]);
  }
  return merged;
}

const MAX_ENTRIES = 500;
const EMPTY: ConsoleEntry[] = [];

const histories = new Map<string, ConsoleEntry[]>();
const listeners = new Map<string, Set<() => void>>();

function subscribe(id: string, listener: () => void): () => void {
  let set = listeners.get(id);
  if (!set) {
    set = new Set();
    listeners.set(id, set);
  }
  set.add(listener);
  return () => {
    set.delete(listener);
    if (set.size === 0) listeners.delete(id);
  };
}

export function pushConsoleEntry(id: string, entry: ConsoleEntry): void {
  const prev = histories.get(id) ?? EMPTY;
  const next = [...prev, entry];
  histories.set(
    id,
    next.length > MAX_ENTRIES ? next.slice(next.length - MAX_ENTRIES) : next,
  );
  for (const listener of listeners.get(id) ?? []) listener();
}

const cleared = new Map<string, ProcessLogLine>();

export function clearConsole(
  id: string,
  lastLine: ProcessLogLine | null,
): void {
  histories.delete(id);
  if (lastLine === null) cleared.delete(id);
  else cleared.set(id, lastLine);
  for (const listener of listeners.get(id) ?? []) listener();
}

export function useUnclearedLines(
  id: string,
  lines: ProcessLogLine[],
): ProcessLogLine[] {
  const subscribeId = useCallback(
    (listener: () => void) => subscribe(id, listener),
    [id],
  );
  const anchor = useSyncExternalStore(
    subscribeId,
    () => cleared.get(id) ?? null,
  );
  return useMemo(
    () => (anchor === null ? lines : lines.slice(indexAfter(lines, anchor))),
    [anchor, lines],
  );
}

export function useConsoleHistory(id: string): ConsoleEntry[] {
  const subscribeId = useCallback(
    (listener: () => void) => subscribe(id, listener),
    [id],
  );
  return useSyncExternalStore(subscribeId, () => histories.get(id) ?? EMPTY);
}
