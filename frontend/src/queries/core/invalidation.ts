import type { QueryKey } from '@tanstack/react-query';
import {
  type DaemonEvent,
  type Jobs,
  onConnectionChange,
  onDaemonEvent,
  type Topics,
} from '../../api';
import { entryOfProcess } from '../../lib/process-id';
import { invalidate, queryClient } from './client';
import { FOOTPRINT, keys, PLUGIN_CATALOGUE } from './keys';

function processKeys(payload: { id: string }): QueryKey[] {
  const server = entryOfProcess(payload.id, 'server');
  if (server) return [keys.servers.list(), keys.servers.detail(server)];
  const instance = entryOfProcess(payload.id, 'instance');
  if (instance)
    return [
      keys.instances.list(),
      keys.instances.recent(),
      keys.instances.detail(instance),
    ];
  return [];
}

function entryKeys(
  kind: 'servers' | 'instances',
  id: string | null,
): QueryKey[] {
  const out: QueryKey[] = [keys[kind].list()];
  if (id) out.push(keys[kind].detail(id));
  return out;
}

type JobKeys = { [K in keyof Jobs]?: (done: Jobs[K]['done']) => QueryKey[] };

const sweepServers = (): QueryKey[] => [keys.servers.all];
const sweepEntries = (): QueryKey[] => [
  keys.servers.all,
  keys.instances.all,
  keys.content.available(),
];

const JOB_DONE: JobKeys = {
  'server.create': () => [keys.servers.list()],
  'server.update': (done) => entryKeys('servers', done.server.id),
  'instance.update': (done) => entryKeys('instances', done.instance.id),
  'instance.launch': (done) =>
    entryKeys('instances', entryOfProcess(done.processId, 'instance')),
  'java.install': () => [keys.java.runtimes()],
  'server.backup.create': sweepServers,
  'server.backup.restore': sweepServers,
  'server.worlds.import': sweepServers,
  'server.content.add': sweepEntries,
  'server.content.update': sweepEntries,
  'server.content.set_version': sweepEntries,
  'instance.content.add': sweepEntries,
  'instance.content.update': sweepEntries,
  'instance.content.set_version': sweepEntries,
  'instance.modpack.install': sweepEntries,
  'server.modpack.install': sweepEntries,
  'server.modpack.update': sweepEntries,
  'instance.modpack.update': sweepEntries,
  'instance.import': () => [keys.instances.all],
  'instance.export': () => [[FOOTPRINT]],
};

const JOB_FAILED: { [K in keyof Jobs]?: () => QueryKey[] } = {
  'server.create': () => [keys.servers.list()],
};

function doneKeys<K extends keyof Jobs>(
  channel: K,
  done: Jobs[K]['done'],
): QueryKey[] {
  return JOB_DONE[channel]?.(done) ?? [];
}

function jobKeys(event: Topics['job']): QueryKey[] {
  if (event.state === 'done') return doneKeys(event.channel, event);
  if (event.state === 'failed') return JOB_FAILED[event.channel]?.() ?? [];
  return [];
}

const CHANGED: Record<Topics['changed']['scope'], QueryKey[]> = {
  entries: [keys.servers.all, keys.instances.all, keys.content.available()],
  accounts: [keys.accounts.all, keys.skins.all],
  skins: [keys.skins.all],
  config: [keys.config.all, keys.content.all],
  java: [keys.java.all],
  sync: [keys.sync.all],
  screenshots: [keys.screenshots.all],
  cache: [keys.cache.all, [FOOTPRINT]],
  plugins: [],
  badges: [keys.plugins.badges()],
};

export function invalidationKeys(event: DaemonEvent): QueryKey[] {
  switch (event.topic) {
    case 'process.started':
    case 'process.exit':
      return processKeys(event.payload);
    case 'job':
      return jobKeys(event.payload);
    case 'changed':
      return CHANGED[event.payload.scope];
    case 'content.updates_found':
      return [keys.content.available()];
    default:
      return [];
  }
}

const UPSTREAM_KEYS: QueryKey[] = [
  keys.content.all,
  keys.java.all,
  keys.skins.all,
  [...keys.servers.all, 'versions'],
  [...keys.instances.all, 'versions'],
];

let wasOffline = false;

function sweepOnReturnToOnline(status: Topics['net.state']): void {
  const offline = status.state === 'offline';
  if (wasOffline && !offline) for (const key of UPSTREAM_KEYS) invalidate(key);
  wasOffline = offline;
}

function isEntryUpdatesKey({ queryKey }: { queryKey: QueryKey }): boolean {
  const [root, detail, , content, updates] = queryKey;
  return (
    (root === 'servers' || root === 'instances') &&
    detail === 'detail' &&
    content === 'content' &&
    updates === 'updates'
  );
}

function invalidateAll(): void {
  void queryClient.invalidateQueries({
    predicate: ({ queryKey: [root] }) =>
      root !== FOOTPRINT && root !== PLUGIN_CATALOGUE,
  });
}

let started = false;

export function startInvalidation(): Promise<unknown> {
  if (started) return Promise.resolve();
  started = true;
  const events = onDaemonEvent((event) => {
    for (const key of invalidationKeys(event)) invalidate(key);
    if (event.topic === 'content.updates_found')
      void queryClient.invalidateQueries({ predicate: isEntryUpdatesKey });
    if (event.topic === 'net.state') sweepOnReturnToOnline(event.payload);
    if (event.topic === 'changed' && event.payload.scope === 'plugins')
      invalidateAll();
  }).catch(() => {
    // Outside the Tauri shell there are no daemon events to hear.
  });
  const connection = onConnectionChange((state) => {
    if (state === 'connected') invalidateAll();
  }).catch(() => {
    // Same: no bridge, nothing to watch.
  });
  return Promise.all([events, connection]);
}
