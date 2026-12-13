import type { LogLevel } from '@tauri-apps/plugin-log';

import { client } from './client';

export interface LogEntry {
  level: LogLevel;
  message: string;
  scope?: string;
  fields: Record<string, string>;
}

export const logApi = {
  write: ({ level, message, scope, fields }: LogEntry) =>
    client.call<void>('plugin:log|log', {
      level,
      message,
      location: scope,
      keyValues: fields,
    }),
};
