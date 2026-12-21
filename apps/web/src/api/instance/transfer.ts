import type { InstallRequest } from '../content';
import { client, type Unlisten } from '../core/transport';
import type { IconChoice, Instance, LoaderKind, Resolution } from './instance';

export interface ImportSource {
  id: string;
  name: string;
  root: string | null;
}

export interface ImportCandidate {
  folder: string;
  name: string;
  gameVersion: string;
  loader: LoaderKind | null;
  loaderName: string;
  loaderVersion: string | null;
  icon: IconChoice | null;
  memoryMax: number | null;
  jvmArgs: string[] | null;
  resolution: Resolution | null;
  pack: InstallRequest | null;
}

export interface ExportFormat {
  id: string;
  name: string;
  extension: string;
  versioned: boolean;
}

export interface ExportEntry {
  path: string;
  size: number;
}

export interface ExportTree {
  entries: ExportEntry[];
  unchecked: string[];
}

export interface ExportRequest {
  format: string;
  dest: string;
  include: string[];
  name: string;
  version: string;
}

export interface ExportedEvent {
  id: string;
  path: string;
  linksFailed: boolean;
}

const EXPORTED_EVENT = 'instance:exported';

export const transferApi = {
  importSources: () =>
    client.call<ImportSource[]>('instance', 'import_sources'),
  importCandidates: (source: string, root: string) =>
    client.call<ImportCandidate[]>('instance', 'import_candidates', {
      source,
      root,
    }),
  importInstance: (source: string, root: string, folder: string) =>
    client.call<Instance>('instance', 'import_instance', {
      source,
      root,
      folder,
    }),
  exportFormats: () =>
    client.call<ExportFormat[]>('instance', 'export_formats'),
  exportTree: (id: string) =>
    client.call<ExportTree>('instance', 'export_tree', { id }),
  exportInstance: (id: string, request: ExportRequest) =>
    client.call<void>('instance', 'export_instance', { id, request }),
  revealExport: (path: string) =>
    client.call<void>('instance', 'reveal_export', { path }),
  onExported: (handler: (event: ExportedEvent) => void): Promise<Unlisten> =>
    client.listen<ExportedEvent>(EXPORTED_EVENT, handler),
};
