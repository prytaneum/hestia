import { convertFileSrc } from '@tauri-apps/api/core';
import { imageToken } from '@/api/system';
import { logger } from './log';

const log = logger('remote-image');

const SCHEME = 'hestia-image';

/**
 * The shell answers `hestia-image` only to a request that carries its per-launch token, which only
 * this page is given: a plugin's frame, page or worker is not, so it cannot ask the daemon for an image.
 */
let token = '';

export async function loadImageToken(): Promise<void> {
  try {
    token = await imageToken();
  } catch (error) {
    log.error({ error: String(error) }, 'no image token; remote images fail');
  }
}

const fetchUrl = (query: string) =>
  `${convertFileSrc('fetch', SCHEME)}?${query}&t=${encodeURIComponent(token)}`;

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
  return fetchUrl(`u=${encodeURIComponent(src)}${origin}`);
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
  return fetchUrl(`p=${encodeURIComponent(plugin)}&${target}`);
}

function pluginTarget(digest: string, src: string) {
  if (src.toLowerCase().startsWith('https://')) {
    return `u=${encodeURIComponent(src)}`;
  }
  if (!digest || !src.startsWith('assets/')) return undefined;
  return `a=${encodeURIComponent(src)}&d=${encodeURIComponent(digest)}`;
}

export function listingIcon(repository: string, plugin: string): string {
  return fetchUrl(
    `r=${encodeURIComponent(repository)}&p=${encodeURIComponent(plugin)}`,
  );
}
