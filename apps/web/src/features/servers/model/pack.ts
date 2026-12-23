import type { InstallRequest, Project, ProjectVersion } from '@/api/content';
import type { PackInfo } from '@/api/server';

export type PackSource =
  | { kind: 'project'; request: InstallRequest }
  | { kind: 'file'; path: string };

export interface PackChoice {
  name: string;
  version: string;
  software: string | undefined;
  gameVersion: string;
  source: PackSource;
}

const LOADERS = ['fabric', 'quilt', 'neoforge', 'forge'];

export function projectPack(
  project: Project,
  versions: ProjectVersion[],
): PackChoice | null {
  const version =
    versions.find(({ channel }) => channel === 'release') ?? versions[0];
  const gameVersion = version?.gameVersions[0];
  if (!gameVersion) return null;
  return {
    name: project.title,
    version: version.number,
    software: LOADERS.find((id) => version.loaders.includes(id)),
    gameVersion,
    source: {
      kind: 'project',
      request: {
        provider: project.provider,
        projectId: project.id,
        versionId: version.id,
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
    source: { kind: 'file', path },
  };
}
