import type { PluginErrorWire } from './protocol';

export const TAGS = [
  'not-found',
  'invalid',
  'denied',
  'unsupported',
  'offline',
  'upstream',
  'busy',
  'failed',
  'other',
] as const;

export type PluginErrorTag = (typeof TAGS)[number];

export class HestiaError extends Error {
  constructor(
    readonly tag: PluginErrorTag,
    readonly detail?: string,
  ) {
    super(detail === undefined ? tag : `${tag}: ${detail}`);
    this.name = 'HestiaError';
  }

  static fromWire({ tag, val }: PluginErrorWire) {
    const known = TAGS.find((candidate) => candidate === tag);
    return new HestiaError(known ?? 'other', val);
  }
}

/** The wire form of a failure, never carrying anything but a plugin-error case. */
export function toWire(failure: unknown): PluginErrorWire {
  if (failure instanceof HestiaError) {
    return { tag: failure.tag, val: failure.detail };
  }
  const tag = (failure as { tag?: unknown } | null)?.tag;
  const val = (failure as { val?: unknown } | null)?.val;
  if (typeof tag === 'string' && TAGS.some((known) => known === tag)) {
    return typeof val === 'string' ? { tag, val } : { tag };
  }
  return { tag: 'failed', val: 'the call failed' };
}
