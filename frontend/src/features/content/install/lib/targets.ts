import { useQuery } from '@tanstack/react-query';
import { useMemo } from 'react';
import type {
  ContentKind,
  ContentMatch,
  Edition,
  InstanceInfo,
  ServerInfo,
} from '@/api';
import { content as contentApi } from '@/api';
import { sourceRef } from '@/features/content/lib';
import { fileName } from '@/lib/path';
import { isServerRunning, runningSessions } from '@/lib/sessions';
import { m } from '@/paraglide/messages.js';
import { entryContentQueries } from '@/queries/entry-content';
import { useInstances } from '@/queries/instance';
import { useServers } from '@/queries/server';

export interface Target {
  id: string;
  name: string;
  type: 'server' | 'instance';
  flavor: string;
  edition: Edition;
  gameVersion: string;
  running: boolean;
  accepts: ContentKind[];
}

export const serverTarget = (s: ServerInfo): Target => ({
  id: s.id,
  name: s.name,
  type: 'server',
  flavor: s.flavor,
  edition: s.edition,
  gameVersion: s.gameVersion,
  running: isServerRunning(s),
  accepts: s.accepts ?? [],
});

export const instanceTarget = (i: InstanceInfo): Target => ({
  id: i.id,
  name: i.name,
  type: 'instance',
  flavor: i.flavor,
  edition: 'java',
  gameVersion: i.gameVersion,
  running: runningSessions(i).length > 0,
  accepts: i.accepts ?? [],
});

export const targetTakesKind = (t: Target, kind: ContentKind): boolean =>
  t.accepts.includes(kind);

export const entryTypeLabel = (type: Target['type']): string =>
  type === 'server'
    ? m['domain.entry_type.server']()
    : m['domain.entry_type.instance']();

export interface PickedFile {
  path: string;
  filename: string;
  kind?: ContentKind;
  detected?: ContentKind;
  valid: boolean;
  reason: string;
  matches: ContentMatch[];
  track: string;
}

export function inspectFiles(paths: string[]): Promise<PickedFile[]> {
  return Promise.all(
    paths.map(async (path): Promise<PickedFile> => {
      const r = await contentApi.inspect(path);
      return {
        path,
        filename: r.filename || fileName(path),
        kind: r.kind,
        detected: r.kind,
        valid: r.valid,
        reason: r.reason,
        matches: r.matches,
        track: r.matches[0]?.project.source ?? contentApi.LOCAL_SOURCE,
      };
    }),
  );
}

export function useTargets(): Target[] {
  const servers = useServers();
  const instances = useInstances();
  return useMemo(
    () => [
      ...(servers.data ?? []).map(serverTarget),
      ...(instances.data ?? []).map(instanceTarget),
    ],
    [servers.data, instances.data],
  );
}

export function useInstalledRefs(
  target: Target,
  kind: ContentKind,
): Set<string> {
  const items = useQuery(entryContentQueries.list(target.type, target.id, kind))
    .data?.items;
  return useMemo(
    () =>
      new Set(
        (items ?? [])
          .filter((i) => i.projectId)
          .map((i) => sourceRef(i.source, i.projectId)),
      ),
    [items],
  );
}
