import type { PluginInfo } from '@/api';
import { PausedNotice } from '../frame/worker-notice';
import { usePluginPause } from '../hooks';

export function PluginPaused({ plugin }: { plugin: PluginInfo }) {
  const ui = usePluginPause(plugin.id);
  if (!ui.paused) return null;
  return (
    <PausedNotice plugin={plugin.name || plugin.id} onResume={ui.resume} />
  );
}
