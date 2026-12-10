import { describe, expect, it } from 'vitest';
import type { KeyRule } from '@/api/types';
import { randomIconGenerator } from '@/features/shared/entry/components/icon-editor/catalog';
import { detailsStepSchema } from '@/features/shared/entry/lib';

const details = (over: Record<string, unknown> = {}) => ({
  name: 'smp',
  memory: 4,
  motd: '',
  seed: '',
  gamemode: 'survival',
  difficulty: 'normal',
  maxPlayers: '20',
  port: '',
  hardcore: false,
  onlineMode: true,
  icon: randomIconGenerator(),
  eula: true,
  ...over,
});

describe('detailsStepSchema', () => {
  const memory = { min: 2, max: 16 };
  const rules: KeyRule[] = [
    { key: 'max-players', kind: { type: 'integer', min: 1, max: 100 } },
    { key: 'server-port', kind: { type: 'integer', min: 1, max: 65535 } },
  ];
  it.each([
    ['server', { memory: 1 }, false],
    ['server', { memory: 17 }, false],
    ['server', { memory: 16 }, true],
    ['server', { maxPlayers: '' }, false],
    ['server', { maxPlayers: '1.5' }, false],
    ['server', { maxPlayers: '0' }, false],
    ['server', { maxPlayers: '101' }, false],
    ['server', { port: '' }, true],
    ['server', { port: '25565' }, true],
    ['server', { port: '65536' }, false],
    ['server', { port: 'abc' }, false],
    ['server', { eula: false }, false],
    ['instance', { eula: false }, true],
  ] as const)('judges a %s with %j: %s', (kind, over, accepted) => {
    const schema = detailsStepSchema(kind, memory, rules);
    expect(schema.safeParse(details(over)).success).toBe(accepted);
  });

  it('checks the whole-number shape alone until the daemon’s rules arrive', () => {
    const unruled = detailsStepSchema('server', memory, []);
    expect(unruled.safeParse(details({ maxPlayers: '0' })).success).toBe(true);
    expect(unruled.safeParse(details({ maxPlayers: 'x' })).success).toBe(false);
  });
});
