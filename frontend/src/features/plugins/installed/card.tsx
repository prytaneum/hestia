import { PlugsIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import { errorMessage, type PluginInfo } from '@/api';
import { ListingCard } from '@/components/listing-card';
import { Badge } from '@/components/ui/badge';
import { m } from '@/paraglide/messages.js';
import { usePluginNamer } from '@/queries/plugin';
import {
  CardAction,
  isTroubled,
  originLabel,
  PluginStateBadge,
  PluginSwitch,
} from '../components';
import { usePluginIcon, usePluginSwitch } from '../hooks';

export function InstalledCard({ plugin }: { plugin: PluginInfo }) {
  const state = usePluginSwitch(plugin);
  const icon = usePluginIcon(plugin);
  const nameOf = usePluginNamer();
  const needs = plugin.requires.map(nameOf).join(', ');

  return (
    <Link
      to="/plugins/installed/$id"
      params={{ id: plugin.id }}
      className="group block outline-none focus-visible:ring-1 focus-visible:ring-ring"
    >
      <ListingCard
        icon={PlugsIcon}
        image={icon}
        title={plugin.name || plugin.id}
        badges={
          isTroubled(plugin.state) ? (
            <PluginStateBadge state={plugin.state} />
          ) : (
            plugin.source !== 'builtin' && (
              <Badge variant="secondary">{originLabel(plugin.source)}</Badge>
            )
          )
        }
        description={plugin.summary || plugin.id}
        problem={state.error ? errorMessage(state.error) : undefined}
        meta={
          <>
            <span className="font-mono">{plugin.version}</span>
            {needs && (
              <span className="truncate">
                {m['plugin.manager.card.needs']({ names: needs })}
              </span>
            )}
          </>
        }
        action={
          <CardAction>
            <PluginSwitch plugin={plugin} state={state} />
          </CardAction>
        }
      />
    </Link>
  );
}
