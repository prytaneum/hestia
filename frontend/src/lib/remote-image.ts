import { convertFileSrc } from '@tauri-apps/api/core';

const SCHEME = 'hestia-image';

/**
 * The URL the webview loads a remote image from. The daemon fetches it, so the
 * webview never contacts the host; anything that is not an `https` URL (a data
 * URI, a local asset, a relative path) is returned unchanged.
 *
 * `source` is the content source that listed the image. The daemon fetches an
 * image from a plugin's source only from the hosts that plugin was granted, so
 * every image a content project or item names must pass it; skins, avatars and
 * the launcher's own images pass none.
 *
 * `convertFileSrc` picks the scheme's form per platform:
 * `hestia-image://localhost/…`, or `http://hestia-image.localhost/…` on
 * WebView2.
 */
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
 * The URL of a repository listing's icon. The daemon looks it up in the
 * repository's verified index, so the webview never names its URL.
 */
export function listingIcon(repository: string, plugin: string): string {
  return `${convertFileSrc('fetch', SCHEME)}?r=${encodeURIComponent(repository)}&p=${encodeURIComponent(plugin)}`;
}
