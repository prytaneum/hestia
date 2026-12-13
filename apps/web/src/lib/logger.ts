import { LogLevel } from '@tauri-apps/plugin-log';
import pino, { type LogEvent } from 'pino';

import { logApi } from '@/api/log';

const LEVELS: Record<string, LogLevel> = {
  trace: LogLevel.Trace,
  debug: LogLevel.Debug,
  info: LogLevel.Info,
  warn: LogLevel.Warn,
  error: LogLevel.Error,
  fatal: LogLevel.Error,
};

function stringify(value: unknown): string {
  if (value instanceof Error) return value.stack ?? value.message;
  if (typeof value === 'string') return value;
  try {
    return JSON.stringify(value);
  } catch {
    return String(value);
  }
}

function isFields(value: unknown): value is Record<string, unknown> {
  return (
    typeof value === 'object' && value !== null && !(value instanceof Error)
  );
}

function send(label: string, event: LogEvent): void {
  const fields: Record<string, unknown> = Object.assign({}, ...event.bindings);
  const [first, ...rest] = event.messages;
  let messages = event.messages;

  if (first instanceof Error) {
    fields.err = first;
    messages = rest.length > 0 ? rest : [first.message];
  } else if (isFields(first)) {
    Object.assign(fields, first);
    messages = rest;
  }

  const { scope, ...values } = fields;
  const keyValues = Object.fromEntries(
    Object.entries(values).map(([key, value]) => [key, stringify(value)]),
  );

  logApi
    .write({
      level: LEVELS[label] ?? LogLevel.Info,
      message: messages.map(stringify).join(' '),
      scope: typeof scope === 'string' ? scope : undefined,
      fields: keyValues,
    })
    .catch(() => {});
}

export const logger = pino({
  level: import.meta.env.DEV ? 'debug' : 'info',
  browser: {
    transmit: { level: 'trace', send },
  },
});
