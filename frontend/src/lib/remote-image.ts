import { convertFileSrc } from '@tauri-apps/api/core';

const SCHEME = 'hestia-image';

export function remoteImage(src: string, source?: string): string;
export function remoteImage(
  src: string | undefined,
  source?: string,
): string | undefined;
export function remoteImage(
  src: string | undefined,
  source?: string,
): string | undefined {
  if (!src?.toLowerCase().startsWith('https://')) return src;
  const origin = source ? `&s=${encodeURIComponent(source)}` : '';
  return `${convertFileSrc('fetch', SCHEME)}?u=${encodeURIComponent(src)}${origin}`;
}

/**
 * Without a plugin the daemon would fetch under the open policy, and without the digest of the
 * bundle it was drawn from it could not tell a package file from its update, so there is no URL.
 */
export function pluginImage(
  plugin: string,
  digest: string,
  src: string,
): string | undefined {
  const target = pluginTarget(digest, src);
  if (!plugin || !target) return undefined;
  return `${convertFileSrc('fetch', SCHEME)}?p=${encodeURIComponent(plugin)}&${target}`;
}

function pluginTarget(digest: string, src: string) {
  if (src.toLowerCase().startsWith('https://')) {
    return `u=${encodeURIComponent(src)}`;
  }
  if (!digest || !src.startsWith('assets/')) return undefined;
  return `a=${encodeURIComponent(src)}&d=${encodeURIComponent(digest)}`;
}

export function listingIcon(repository: string, plugin: string): string {
  return `${convertFileSrc('fetch', SCHEME)}?r=${encodeURIComponent(repository)}&p=${encodeURIComponent(plugin)}`;
}
