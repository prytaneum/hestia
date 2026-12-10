import { describe, expect, it } from 'vitest';
import type { ArchiveEntry } from '@/api';
import {
  buildTree,
  excludedRoots,
  selectedBytes,
} from '@/features/entry/lib/tree';

function entry(path: string, sizeBytes: number, directory = false): ArchiveEntry {
  return {
    path,
    name: path.split('/').pop() ?? path,
    directory,
    sizeBytes,
    referenced: false,
  };
}

const LISTING: ArchiveEntry[] = [
  entry('content.json', 100),
  entry('data', 3000, true),
  entry('data/options.txt', 200),
  entry('data/saves', 2800, true),
  entry('data/saves/New World', 2000, true),
  entry('data/saves/Testing', 800, true),
  entry('mods', 5000, true),
  entry('mods/sodium.jar', 5000),
];

describe('an export selection', () => {
  it('sends only the topmost unchecked path, a shared name prefix being no parent', () => {
    const excluded = new Set([
      'data/save',
      'data/saves',
      'data/saves/Testing',
      'mods/sodium.jar',
    ]);
    expect(excludedRoots(excluded)).toEqual([
      'data/save',
      'data/saves',
      'mods/sodium.jar',
    ]);
  });

  it.each([
    ['nothing excluded', [], 8100],
    ['a leaf excluded', ['data/saves/Testing'], 7300],
    ['a directory excluded', ['data/saves'], 5300],
    ['a root excluded', ['data'], 5100],
  ])('sizes what is left with %s', (_, excluded, size) => {
    expect(selectedBytes(buildTree(LISTING), new Set(excluded))).toBe(size);
  });
});
