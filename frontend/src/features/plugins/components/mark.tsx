import { PlugsIcon } from '@phosphor-icons/react';
import { cn } from '@/lib/utils';
import { usePlugins } from '@/queries/plugin';
import { usePluginIcon } from '../hooks';

export function PluginOrigin({
  plugin,
  className,
}: {
  plugin: string;
  className?: string;
}) {
  const { list } = usePlugins();
  const info = list?.find((candidate) => candidate.id === plugin);
  const icon = usePluginIcon(info);
  return (
    <PluginMark name={info?.name || plugin} icon={icon} className={className} />
  );
}

/** Host chrome that says whose content this is, drawn where a plugin's words could pass for Hestia's. */
export function PluginMark({
  name,
  icon,
  className,
}: {
  name: string;
  icon?: string;
  className?: string;
}) {
  return (
    <span
      className={cn(
        'inline-flex items-center gap-1.5 text-xs text-muted-foreground',
        className,
      )}
    >
      {icon ? (
        <img src={icon} alt="" className="size-4 rounded-none object-cover" />
      ) : (
        <PlugsIcon aria-hidden className="size-4" />
      )}
      {name}
    </span>
  );
}
