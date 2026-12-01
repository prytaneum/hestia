import type { Environment } from '@hestia/ui/host';
import type { PluginUiBundleResult } from '@/api';
import * as api from '@/api';
import { getLocale } from '@/paraglide/runtime.js';
import { IframeHost } from './iframe-host';

const RIGHT_TO_LEFT = new Set(['ar', 'dv', 'fa', 'he', 'ps', 'sd', 'ur', 'yi']);

export function environmentOf(
  bundle: PluginUiBundleResult,
  locale: string,
): Environment {
  return {
    appearance: document.documentElement.classList.contains('dark')
      ? 'dark'
      : 'light',
    locale,
    direction: RIGHT_TO_LEFT.has(locale.split('-')[0]) ? 'rtl' : 'ltr',
    messages: bundle.messages.messages,
    fallback: bundle.fallback,
  };
}

export interface Launch {
  digest: string;
  environment: Environment;
}

/**
 * An unstarted frame host for `plugin` and what it is started with. The caller owns the host:
 * the watchdog it is given to is the only one to `start` it, at `digest`, after `ready` settles.
 */
export function launchFrame(plugin: string): {
  host: IframeHost;
  ready: Promise<Launch>;
} {
  const locale = getLocale();
  const ready = api.plugin.uiBundle(plugin, locale).then((bundle) => ({
    digest: bundle.digest,
    environment: environmentOf(bundle, locale),
  }));
  return { host: new IframeHost(), ready };
}
