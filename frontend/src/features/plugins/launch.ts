import type { Environment } from '@hestia/ui/host';
import type { PluginUiBundleResult } from '@/api';
import * as api from '@/api';
import { logger } from '@/lib/log';
import { getLocale } from '@/paraglide/runtime.js';
import { Frame } from './frame';
import { IframeHost } from './iframe-host';
import { Watchdog } from './watchdog';

const log = logger('plugin-ui');
const RIGHT_TO_LEFT = new Set(['ar', 'dv', 'fa', 'he', 'ps', 'sd', 'ur', 'yi']);

export const directionOf = (locale: string): Environment['direction'] =>
  RIGHT_TO_LEFT.has(locale.split('-')[0]) ? 'rtl' : 'ltr';

export function environmentOf(
  bundle: PluginUiBundleResult,
  locale: string,
): Environment {
  return {
    appearance: document.documentElement.classList.contains('dark')
      ? 'dark'
      : 'light',
    locale,
    direction: directionOf(locale),
    messages: bundle.messages.messages,
    fallback: bundle.fallback,
  };
}

export function launchFrame(plugin: string): Frame {
  const locale = getLocale();
  const host = new IframeHost();
  const watchdog = new Watchdog(host, plugin);
  const frame = new Frame(host, watchdog);
  api.plugin.uiBundle(plugin, locale).then(
    (bundle) => {
      host.post({
        type: 'environment',
        environment: environmentOf(bundle, locale),
      });
      frame.served = { frame: bundle.frame, pages: bundle.pages };
      watchdog.bind(bundle.digest);
    },
    (error) => {
      frame.fail();
      log.warn({ plugin, error: String(error) }, 'no plugin bundle');
    },
  );
  return frame;
}
