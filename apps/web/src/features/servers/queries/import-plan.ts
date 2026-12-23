import type { InspectedServer } from '@/api/server';
import { nameKeys, unusedName } from '@/lib/names';

import { type ImportFormValues, suggestedPort } from '../model/import-form';
import { type CreatePlan, useCreatePlan, useTargetRemote } from './create-plan';
import { useInspectServer, useServersOn } from './servers';
import { useSoftwareGameVersions, useSoftwareList } from './software';

export interface ImportPlan extends CreatePlan {
  files: InspectedServer | undefined;
  reading: boolean;
  problem: unknown;
  recognised: boolean;
  settled: boolean;
  foundSoftware: string | undefined;
  port: string;
  taken: ReadonlySet<string>;
}

export function useImportPlan(
  values: ImportFormValues,
  path: string | null,
): ImportPlan {
  const { remote } = useTargetRemote(values.remote);
  const inspection = useInspectServer(remote ?? '', path);
  const files = path === null ? undefined : inspection.data;
  const found = files?.found;
  const taken = nameKeys(useServersOn(remote ?? ''));
  const plan = useCreatePlan(
    {
      ...values,
      software: values.software || found?.software || '',
      gameVersion: values.gameVersion || found?.gameVersion || '',
      name: values.name.trim() || (files ? unusedName(files.name, taken) : ''),
    },
    null,
    false,
  );
  const games = useSoftwareGameVersions(remote ?? '', found?.software ?? '');
  const software = useSoftwareList(remote ?? '').data;
  const original =
    found?.replaces === null &&
    plan.software?.id === found.software &&
    plan.gameVersion === found.gameVersion;

  return {
    ...plan,
    softwareVersion:
      values.softwareVersion ??
      (original ? found.softwareVersion : null) ??
      plan.softwareVersion,
    files,
    reading: path !== null && inspection.isFetching,
    problem: inspection.error,
    recognised:
      !found ||
      (found.software !== null &&
        found.replaces === null &&
        (games.data === undefined ||
          games.data.some(({ id }) => id === found.gameVersion))),
    settled:
      found !== undefined &&
      !inspection.isFetching &&
      (found.software === null || games.isFetched),
    foundSoftware: software?.find(({ id }) => id === found?.software)?.name,
    port: values.port ?? suggestedPort(found),
    taken,
  };
}
