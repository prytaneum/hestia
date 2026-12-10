import { plugin as pluginApi, system } from '@/api';
import { logger } from '@/lib/log';
import { getLocale } from '@/paraglide/runtime.js';
import { queryClient } from '@/queries/core/client';
import { keys } from '@/queries/core/keys';
import { recordPageKill } from './watchdog';

const log = logger('plugin-ui');

export const BEAT_MS = 1000;

const shown = new Map<string, number>();
let beat: ReturnType<typeof setInterval> | undefined;

const tellVisibility = () => {
  system.frameVisible(!document.hidden).catch(() => {});
};

function tellShell() {
  const plugins = [...shown.keys()];
  system.frameShown(plugins).catch(() => {
    log.warn({ plugins }, 'the shell was not told which frame pages are shown');
  });
  if (plugins.length === 0) {
    clearInterval(beat);
    beat = undefined;
    document.removeEventListener('visibilitychange', tellVisibility);
    return;
  }
  tellVisibility();
  document.addEventListener('visibilitychange', tellVisibility);
  beat ??= setInterval(() => {
    system.frameBeat().catch(() => {});
  }, BEAT_MS);
}

/**
 * Tells the shell a page of the plugin is shown and beats for it until released. A page that
 * never yields stops the beat with the rest of the app, which is how the shell finds it. While the
 * document is hidden the webview throttles timers, so the shell is told and expects no beat.
 */
export function holdFrame(plugin: string): () => void {
  shown.set(plugin, (shown.get(plugin) ?? 0) + 1);
  tellShell();
  return () => {
    const left = (shown.get(plugin) ?? 1) - 1;
    if (left > 0) shown.set(plugin, left);
    else shown.delete(plugin);
    tellShell();
  };
}

/** After the shell restarted the web content: pauses each plugin whose page hung, as a worker's third kill does. */
export async function recoverHungFrames(): Promise<void> {
  const hung = await system.hungFrames().catch(() => []);
  for (const plugin of hung) {
    log.warn({ plugin }, 'a frame page stopped answering and was closed');
    try {
      const { digest } = await pluginApi.uiBundle(plugin, getLocale());
      recordPageKill(plugin, digest);
    } catch {
      log.warn({ plugin }, 'the hung page could not be counted as a kill');
    }
    try {
      await pluginApi.setUiState(plugin, { paused: true });
      await queryClient.invalidateQueries({
        queryKey: keys.plugins.ui(plugin),
      });
    } catch {
      log.warn({ plugin }, 'the hung plugin was not paused');
    }
  }
}
