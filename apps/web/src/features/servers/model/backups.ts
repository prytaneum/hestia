import type { Backup } from '@/api/server';
import { capitalize, formatMoment, toDateTime } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

export type FinishedBackup = Extract<Backup, { state: 'finished' }>;

export interface BackupTarget {
  remote: string;
  backup: Backup;
}

export const kindLabel: Record<Backup['kind'], (() => string) | null> = {
  automatic: null,
  manual: m['app.servers.backups.manual'],
  beforeRestore: m['app.servers.backups.before_restore'],
};

export function isFinished(backup: Backup): backup is FinishedBackup {
  return backup.state === 'finished';
}

export function backupTitle(backup: Backup): string {
  return capitalize(formatMoment(backup.createdAt));
}

export function backupFileName({ server, createdAt }: Backup): string {
  return `${server} ${toDateTime(createdAt).toFormat('yyyy-MM-dd HH-mm')}`;
}

export function totalSize(backups: FinishedBackup[]): number {
  return backups.reduce((sum, { size }) => sum + size, 0);
}
