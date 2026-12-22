import type { AppError } from '@/api/core/error';
import type { ConsoleLine, ConsoleUpdate } from '@/api/server';
import type { LogRow } from '@/components/log-view';

const LINE_CAPACITY = 10_000;
const HISTORY_CAPACITY = 100;
const LEVEL = /^\W*(?:[\d:. ]+)?[^\]]*?\b(WARN|ERROR|FATAL|SEVERE)\]/;

export interface Completion {
  id: number;
  start: number;
  values: string[];
}

export interface ConsoleState {
  stream: number | null;
  live: boolean;
  error: AppError | null;
  lines: ConsoleLine[];
  completion: Completion | null;
}

export const EMPTY_CONSOLE: ConsoleState = {
  stream: null,
  live: false,
  error: null,
  lines: [],
  completion: null,
};

export function applyUpdate(
  state: ConsoleState,
  update: ConsoleUpdate,
): ConsoleState {
  switch (update.type) {
    case 'connected':
      return { ...state, live: true, error: null };
    case 'disconnected':
      return { ...state, live: false, error: update.error, completion: null };
    case 'logs':
      return {
        ...state,
        lines: [...state.lines, ...update.lines].slice(-LINE_CAPACITY),
      };
    case 'sent':
      return { ...state, error: null };
    case 'rejected':
      return { ...state, error: update.error };
    case 'suggestions':
      return {
        ...state,
        completion: {
          id: update.id,
          start: update.start,
          values: update.values,
        },
      };
  }
}

export function commandHistory(lines: ConsoleLine[]): string[] {
  const commands = lines
    .filter((line) => line.source === 'command')
    .map((line) => line.text)
    .filter((text, index, all) => text !== all[index - 1]);
  return commands.slice(-HISTORY_CAPACITY);
}

export function consoleRow({ source, text }: ConsoleLine): LogRow {
  if (source === 'command') {
    return { text: `> ${text}`, className: 'font-medium text-foreground' };
  }
  if (source === 'hestia') return { text, className: 'text-ember' };
  const level = LEVEL.exec(text)?.[1];
  if (!level) return { text };
  return {
    text,
    className: level === 'WARN' ? 'text-warning' : 'text-destructive',
  };
}
