import { useQuery } from '@tanstack/react-query';
import type { PluginInfo } from '@/api';
import { pluginQueries } from '@/queries/plugin';

export function usePluginIcon(plugin?: PluginInfo): string | undefined {
  const shown = plugin?.hasIcon === true;
  const { data } = useQuery({
    ...pluginQueries.icon(plugin?.id ?? ''),
    enabled: shown,
  });
  return shown && data?.image
    ? `data:${data.image.mime};base64,${data.image.bytes}`
    : undefined;
}
