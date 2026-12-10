import { PlugsIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import { errorMessage, type PluginInfo } from '@/api';
import { ListingCard, listingLink } from '@/components/display/listing-card';
import { Badge } from '@/components/ui/badge';
import { m } from '@/paraglide/messages.js';
import { usePluginNamer } from '@/queries/plugin';
import {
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

  const title = plugin.name || plugin.id;

  return (
    <ListingCard
      icon={PlugsIcon}
      image={icon}
      title={title}
      link={
        <Link
          to="/plugins/installed/$id"
          params={{ id: plugin.id }}
          aria-label={title}
          className={listingLink}
        />
      }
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
      action={<PluginSwitch plugin={plugin} state={state} />}
    />
  );
}
