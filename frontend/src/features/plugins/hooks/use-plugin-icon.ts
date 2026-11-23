import { useQuery } from '@tanstack/react-query';
import type { PluginInfo } from '@/api';
import { pluginQueries } from '@/queries/plugin';

export function usePluginIcon(plugin: PluginInfo): string | undefined {
  const { data } = useQuery({
    ...pluginQueries.icon(plugin.id),
    enabled: plugin.hasIcon,
  });
  return plugin.hasIcon && data?.image
    ? `data:${data.image.mime};base64,${data.image.bytes}`
    : undefined;
}
