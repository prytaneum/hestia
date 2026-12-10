import { describe, expect, it } from 'vitest';
import type { DaemonEvent } from '@/api';
import { listServers } from '@/mock/state/entries';
import { invalidationKeys } from '@/queries/core/invalidation';
import { keys } from '@/queries/core/keys';

const server = listServers()[0];
const results = { server, warnings: [], failures: [] };

const job = (payload: Record<string, unknown>) =>
  ({ topic: 'job', payload: { id: 'job-1', ...payload } }) as DaemonEvent;

const CASES: [string, DaemonEvent, unknown[]][] = [
  [
    'a server process starting',
    { topic: 'process.started', payload: { id: 'server-smp', pid: 1 } },
    [keys.servers.list(), keys.servers.detail('smp')],
  ],
  [
    'an instance session exiting',
    {
      topic: 'process.exit',
      payload: { id: 'instance-modded_3', state: 'exited', success: true },
    },
    [
      keys.instances.list(),
      keys.instances.recent(),
      keys.instances.detail('modded'),
    ],
  ],
  [
    'a process that is no entry',
    {
      topic: 'process.exit',
      payload: { id: 'tray-1', state: 'exited', success: true },
    },
    [],
  ],
  [
    'a failed create',
    job({
      channel: 'server.create',
      state: 'failed',
      error: { kind: 'internal', detail: 'boom' },
    }),
    [keys.servers.list()],
  ],
  [
    'a finished update, naming its server',
    job({ channel: 'server.update', state: 'done', ...results }),
    [keys.servers.list(), keys.servers.detail(server.id)],
  ],
  [
    'a finished launch, naming its instance by process id',
    job({
      channel: 'instance.launch',
      state: 'done',
      processId: 'instance-vanilla_1',
    }),
    [keys.instances.list(), keys.instances.detail('vanilla')],
  ],
  [
    'a job still reporting progress',
    job({ channel: 'server.create', state: 'progress' }),
    [],
  ],
  [
    'a check that found updates',
    { topic: 'content.updates_found', payload: { fresh: 2 } },
    [keys.content.available()],
  ],
];

describe('the daemon-topic invalidation map', () => {
  it.each(CASES)('names what %s outdates', (_, event, outdated) => {
    expect(invalidationKeys(event)).toEqual(outdated);
  });
});
