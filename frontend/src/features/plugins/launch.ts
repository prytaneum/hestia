import type { Environment } from '@hestia/ui/host';
import type { PluginUiBundleResult } from '@/api';
import * as api from '@/api';
import { logger } from '@/lib/log';
import { getLocale } from '@/paraglide/runtime.js';
import type { FrameHost } from './frame-host';
import { IframeHost } from './iframe-host';

const RIGHT_TO_LEFT = new Set(['ar', 'dv', 'fa', 'he', 'ps', 'sd', 'ur', 'yi']);
const log = logger('plugin-ui');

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

/**
 * A frame for `plugin` that starts once the daemon names its bundle. A frame that cannot start
 * stays silent, which the watchdog reads like any other.
 */
export function launchFrame(plugin: string): FrameHost {
  const host = new IframeHost();
  const locale = getLocale();
  api.plugin.uiBundle(plugin, locale).then(
    (bundle) => {
      if (host.terminated) return;
      host.start(plugin, bundle.digest);
      host.post({
        type: 'environment',
        environment: environmentOf(bundle, locale),
      });
    },
    (error) => log.warn({ plugin, error: String(error) }, 'frame not started'),
  );
  return host;
}
