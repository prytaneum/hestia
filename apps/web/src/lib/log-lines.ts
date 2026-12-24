export type LogLevel = 'info' | 'warn' | 'error';
export type LogTone = 'command' | 'note';

export interface LogRow {
  id: number;
  text: string;
  level: LogLevel;
  entry: number;
  lead: number;
  tone?: LogTone;
}
