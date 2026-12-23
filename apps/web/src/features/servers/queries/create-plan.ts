import type { Remote } from '@/api/daemon';
import type { Software } from '@/api/server';
import { useRemotes } from '@/features/daemon';
import { recommendedLoaderVersion, resolveVersion } from '@/features/instances';

import { type CreateFormValues, packServerName } from '../model/create-form';
import { clampMemory, memoryCeiling } from '../model/memory';
import type { PackChoice } from '../model/pack';
import {
  useSoftwareGameVersions,
  useSoftwareList,
  useSoftwareVersions,
} from './software';
import { useMachineStats } from './stats';

export interface CreatePlan {
  remotes: Remote[];
  remote: string;
  software: Software | undefined;
  missing: string | undefined;
  gameVersion: string;
  softwareVersion: string | null;
  name: string;
  memoryMax: number;
  memoryCeiling: number;
  available: boolean;
}

export function useTargetRemote(chosen: string) {
  const remotes = (useRemotes().data ?? []).filter(
    ({ state }) => state === 'connected',
  );
  const remote = remotes.find(({ name }) => name === chosen) ?? remotes[0];
  return { remotes, remote: remote?.name };
}

export function useCreatePlan(
  values: Omit<CreateFormValues, 'port'>,
  pack: PackChoice | null,
  preselect = true,
): CreatePlan {
  const fromProject = pack?.source.kind === 'project';
  const { remotes, remote } = useTargetRemote(values.remote);
  const list = useSoftwareList(remote ?? '').data;
  const software =
    values.software || fromProject || !preselect
      ? list?.find(({ id }) => id === values.software)
      : list?.[0];
  const games = useSoftwareGameVersions(remote ?? '', software?.id ?? '');
  const gameVersion = resolveVersion(games.data, values.gameVersion);
  const versions = useSoftwareVersions(
    remote ?? '',
    software?.id ?? '',
    gameVersion,
  );
  const ceiling = memoryCeiling(useMachineStats(remote ?? '')?.memory.total);

  return {
    remotes,
    remote: remote ?? '',
    software,
    missing:
      list && !software && !fromProject
        ? values.software || undefined
        : undefined,
    gameVersion,
    softwareVersion:
      values.softwareVersion ??
      recommendedLoaderVersion(versions.data ?? [])?.id ??
      null,
    name:
      values.name.trim() ||
      (pack && packServerName(pack)) ||
      [software?.name, gameVersion].filter(Boolean).join(' '),
    memoryMax: clampMemory(values.memoryMax, ceiling),
    memoryCeiling: ceiling,
    available: fromProject
      ? remote !== undefined
      : software !== undefined && versions.isSuccess,
  };
}
