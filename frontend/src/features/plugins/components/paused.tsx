import type { PluginInfo } from '@/api';
import { usePluginPause } from '../hooks';
import { PausedNotice } from '../worker-notice';

export function PluginPaused({ plugin }: { plugin: PluginInfo }) {
  const ui = usePluginPause(plugin.id);
  if (!ui.paused) return null;
  return (
    <PausedNotice plugin={plugin.name || plugin.id} onResume={ui.resume} />
  );
}
