import { expect, it } from 'vitest';
import { keys, scopedToEntry } from '@/queries/core/keys';

it('reads a miss as a vanished entry only for what one entry or session owns', () => {
  for (const key of [
    keys.servers.detail('smp'),
    keys.servers.contentList('smp', 'mod'),
    keys.servers.info('smp'),
    keys.instances.logs('modded', 'instance-modded_1'),
    keys.instances.info('modded'),
    keys.plugins.grant('watcher'),
  ]) {
    expect(scopedToEntry(key), key.join('.')).toBe(true);
  }
  for (const key of [
    keys.servers.list(),
    keys.instances.flavors(),
    keys.plugins.list(),
    keys.instances.serverStatus('a:25565'),
    keys.content.project('modrinth', 'sodium'),
    keys.transfer.archive('/tmp/x.hestia'),
  ]) {
    expect(scopedToEntry(key), key.join('.')).toBe(false);
  }
});
