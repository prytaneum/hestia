import type { AppError } from '@/api/core/error';
import type { ConsoleLine, ConsoleUpdate, MarkedLine } from '@/api/server';
import type { LogRow } from '@/lib/log-lines';

const LINE_CAPACITY = 10_000;
const HISTORY_CAPACITY = 100;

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

function serverRow(
  id: number,
  { text, mark }: MarkedLine,
  previous: LogRow | undefined,
): LogRow {
  if (mark) return { id, text, level: mark.level, entry: id, lead: mark.lead };
  const entry = previous?.tone === undefined ? previous : undefined;
  return {
    id,
    text,
    level: entry?.level ?? 'info',
    entry: entry?.entry ?? id,
    lead: 0,
  };
}

export function logRows(lines: MarkedLine[]): LogRow[] {
  const rows: LogRow[] = [];
  for (const [index, line] of lines.entries()) {
    rows.push(serverRow(index, line, rows.at(-1)));
  }
  return rows;
}

export function consoleRows(lines: ConsoleLine[]): LogRow[] {
  const rows: LogRow[] = [];
  for (const line of lines) {
    const { position, source, text } = line;
    if (source === 'server') {
      rows.push(serverRow(position, line, rows.at(-1)));
    } else {
      rows.push({
        id: position,
        text: source === 'command' ? `> ${text}` : text,
        level: 'info',
        entry: position,
        lead: 0,
        tone: source === 'command' ? 'command' : 'note',
      });
    }
  }
  return rows;
}
