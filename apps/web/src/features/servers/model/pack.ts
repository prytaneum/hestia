import type {
  Folder,
  InstallRequest,
  Project,
  ProjectVersion,
} from '@/api/content';
import type { Pack, PackInfo, PackUpdate } from '@/api/server';
import { needsLoader } from '@/features/content';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

export type PackSource =
  | { kind: 'project'; request: InstallRequest }
  | { kind: 'file'; path: string };

export interface PackChoice {
  name: string;
  version: string;
  software: string | undefined;
  gameVersion: string | undefined;
  serverPackSize: number | null;
  source: PackSource;
}

export type PackChange = 'install' | 'update' | 'reinstall';

const LOADERS = ['fabric', 'quilt', 'neoforge', 'forge'];

const DISABLED = /\.disabled$/i;

export function newestVersion(
  versions: ProjectVersion[],
): ProjectVersion | undefined {
  return versions.find(({ channel }) => channel === 'release') ?? versions[0];
}

function newestGame(versions: string[]): string | undefined {
  return versions
    .filter((version) => /^[\d.]+$/.test(version))
    .sort((a, b) => b.localeCompare(a, undefined, { numeric: true }))[0];
}

export function projectPack(
  project: Pick<Project, 'provider' | 'id' | 'title'>,
  release: PackUpdate,
): PackChoice {
  return {
    name: project.title,
    version: release.version,
    software: LOADERS.find((id) => release.loaders.includes(id)),
    gameVersion: newestGame(release.gameVersions),
    serverPackSize: release.serverPackSize,
    source: {
      kind: 'project',
      request: {
        provider: project.provider,
        projectId: project.id,
        versionId: release.versionId,
      },
    },
  };
}

export function filePack(path: string, info: PackInfo): PackChoice {
  return {
    name: info.name,
    version: info.version,
    software: info.loader,
    gameVersion: info.gameVersion,
    serverPackSize: null,
    source: { kind: 'file', path },
  };
}

export function packLabel({ name, version }: PackChoice): string {
  return version.includes(name) ? version : `${name} ${version}`;
}

export function packDownload({ serverPackSize }: PackChoice): string {
  return serverPackSize === null
    ? m['app.servers.pack.download_modpack']()
    : m['app.servers.pack.download_server_pack']({
        size: formatBytes(serverPackSize),
      });
}

export function packChange(
  installed: Pack | null | undefined,
  pack: PackChoice,
): PackChange {
  if (!installed || !isSamePack(installed, pack)) return 'install';
  return installed.version === pack.version ? 'reinstall' : 'update';
}

function isSamePack({ link, name }: Pack, pack: PackChoice): boolean {
  if (pack.source.kind === 'file') return !link && name === pack.name;
  const { provider, projectId } = pack.source.request;
  return link?.provider === provider && link.projectId === projectId;
}

export function addedByHand<T extends { folder: Folder; path?: string }>(
  files: T[],
  installed: Pack | null | undefined,
): T[] {
  const packed = new Set(installed?.files.map(contentKey));
  return files.filter(
    ({ folder, path }) =>
      needsLoader(folder.kind) && path && !packed.has(contentKey(path)),
  );
}

function contentKey(path: string): string {
  return path.replace(DISABLED, '').toLowerCase();
}
