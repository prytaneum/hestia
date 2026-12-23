import type { FileFilter } from '@/api/native/dialog';
import type { FoundServer, ImportServer, InspectedServer } from '@/api/server';
import { m } from '@/paraglide/messages.js';

import {
  type CreateFormValues,
  type CreateStep,
  createFormDefaults,
} from './create-form';
import { parsePort } from './ports';

export interface ImportFormValues extends Omit<CreateFormValues, 'port'> {
  port: string | null;
}

export const importFormDefaults: ImportFormValues = {
  ...createFormDefaults,
  port: null,
};

export const ARCHIVE_FILTERS: FileFilter[] = [
  { name: 'Zip', extensions: ['zip'] },
];

export function importSteps(recognised: boolean): readonly CreateStep[] {
  return recognised
    ? ['files', 'setup', 'import']
    : ['files', 'software', 'setup', 'import'];
}

export function suggestedPort(found: FoundServer | undefined): string {
  return found?.port && found.port.takenBy === null
    ? String(found.port.port)
    : '';
}

export function portNote(found: FoundServer | undefined): string | undefined {
  if (!found?.port?.takenBy) return undefined;
  return m['app.servers.import.port_taken']({
    port: String(found.port.port),
    server: found.port.takenBy,
  });
}

export function softwareNote(
  found: FoundServer,
  softwareName: string | undefined,
): string {
  if (!found.software || !softwareName) {
    return m['app.servers.import.unknown_software']();
  }
  if (found.replaces) {
    return m['app.servers.import.replaced']({
      name: found.replaces,
      software: softwareName,
    });
  }
  return found.gameVersion
    ? m['app.servers.import.version_missing']({
        software: softwareName,
        version: found.gameVersion,
      })
    : m['app.servers.import.unknown_version']();
}

export function importRequest(
  files: InspectedServer,
  resolved: {
    name: string;
    software: string;
    softwareVersion: string | null;
    gameVersion: string;
    memoryMax: number;
    port: string;
    eula: boolean;
  },
): ImportServer {
  return {
    name: resolved.name,
    software: resolved.software,
    softwareVersion: resolved.softwareVersion,
    gameVersion: resolved.gameVersion,
    port: parsePort(resolved.port.trim()) ?? null,
    memoryMax: resolved.memoryMax,
    eula: resolved.eula,
    root: files.root,
    size: files.size,
  };
}
