import { client, type Unlisten } from '../core/transport';
import type {
  ExportedEvent,
  ExportFormat,
  ExportRequest,
  ExportTree,
  ImportCandidate,
  ImportSource,
  Instance,
  RunsOn,
} from '../generated/desktop';

export type {
  ExportEntry,
  ExportedEvent,
  ExportFormat,
  ExportRequest,
  ExportTree,
  ImportCandidate,
  ImportSource,
  RunsOn,
} from '../generated/desktop';

const EXPORTED_EVENT = 'instance:exported';

export const transferApi = {
  importSources: () =>
    client.call<ImportSource[]>('instance', 'import_sources'),
  importCandidates: (source: string, root: string) =>
    client.call<ImportCandidate[]>('instance', 'import_candidates', {
      source,
      root,
    }),
  importInstance: (
    source: string,
    root: string,
    folder: string,
    runsOn: RunsOn | null,
  ) =>
    client.call<Instance>('instance', 'import_instance', {
      source,
      root,
      folder,
      runsOn,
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
