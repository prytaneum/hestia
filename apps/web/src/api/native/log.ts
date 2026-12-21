import { invoke } from '@tauri-apps/api/core';
import { LogLevel } from '@tauri-apps/plugin-log';

export type LogLevelName = 'trace' | 'debug' | 'info' | 'warn' | 'error';

export interface LogEntry {
  level: LogLevelName;
  message: string;
  scope?: string;
  fields: Record<string, string>;
}

const LEVELS: Record<LogLevelName, LogLevel> = {
  trace: LogLevel.Trace,
  debug: LogLevel.Debug,
  info: LogLevel.Info,
  warn: LogLevel.Warn,
  error: LogLevel.Error,
};

export const logApi = {
  write: ({ level, message, scope, fields }: LogEntry) =>
    invoke<void>('plugin:log|log', {
      level: LEVELS[level],
      message,
      location: scope,
      keyValues: fields,
    }),
};
