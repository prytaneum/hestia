import { ClockCounterClockwiseIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import {
  CHANNELS,
  type Channel,
  type ContentTarget,
  type Project,
  type ProjectVersion,
} from '@/api/content';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Badge } from '@/components/ui/badge';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemTitle,
} from '@/components/ui/item';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Skeleton } from '@/components/ui/skeleton';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { formatDate } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { gameSummary } from '../model/filters';
import { useVersions } from '../queries/browse';
import type { PendingInstall } from '../queries/installs';
import { InstallAction } from './browse-install-action';

const SKELETON_KEYS = ['a', 'b', 'c', 'd', 'e'];

const channelLabel: Record<Channel, () => string> = {
  release: m['app.content.channel.release'],
  beta: m['app.content.channel.beta'],
  alpha: m['app.content.channel.alpha'],
};

export function ProjectVersions({
  project,
  target,
  installedVersion,
  pending,
  onInstall,
}: {
  project: Project;
  target: ContentTarget;
  installedVersion: string | undefined;
  pending: PendingInstall | undefined;
  onInstall: (versionId: string) => void;
}) {
  const [hidden, setHidden] = useState<Channel[]>([]);
  const versions = useVersions(
    project.provider,
    project.id,
    project.kind,
    target,
    true,
  );
  const channels = CHANNELS.filter((channel) =>
    versions.data?.some((version) => version.channel === channel),
  );
  const isPending = (version: ProjectVersion) =>
    pending !== undefined &&
    (pending.versionId === version.id || pending.version === version.number);

  return (
    <ScrollArea className="h-full">
      <div className="flex flex-col gap-3 px-6 py-4">
        {channels.length > 1 && (
          <ToggleGroup
            multiple
            variant="outline"
            size="sm"
            spacing={0}
            aria-label={m['app.content.versions']()}
            value={channels.filter((channel) => !hidden.includes(channel))}
            onValueChange={(shown) =>
              setHidden(channels.filter((channel) => !shown.includes(channel)))
            }
          >
            {channels.map((channel) => (
              <ToggleGroupItem
                key={channel}
                value={channel}
                className="px-2.5!"
              >
                {channelLabel[channel]()}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        )}
        <QueryState
          query={{
            isPending: versions.isPending,
            error: versions.error,
            data: versions.data?.filter(
              (version) => !hidden.includes(version.channel),
            ),
          }}
          pending={
            <div className="flex flex-col gap-2">
              {SKELETON_KEYS.map((key) => (
                <Skeleton key={key} className="h-12" />
              ))}
            </div>
          }
          empty={
            <EmptyState
              icon={<ClockCounterClockwiseIcon />}
              title={m['app.content.no_versions']()}
            />
          }
        >
          {(items) => (
            <ItemGroup className="gap-0! border">
              {items.map((version) => (
                <Item
                  key={version.id}
                  size="sm"
                  role="listitem"
                  className="not-last:border-b-border"
                >
                  <ItemContent className="min-w-0">
                    <ItemTitle>{version.number}</ItemTitle>
                    <ItemDescription>
                      {m['app.content.version_meta']({
                        games: gameSummary(version.gameVersions),
                        date: formatDate(version.published),
                      })}
                    </ItemDescription>
                  </ItemContent>
                  <ItemActions>
                    {version.channel !== 'release' && (
                      <Badge variant="outline">
                        {channelLabel[version.channel]()}
                      </Badge>
                    )}
                    <InstallAction
                      variant="outline"
                      size="sm"
                      disabled={pending !== undefined}
                      state={
                        isPending(version)
                          ? 'installing'
                          : version.id === installedVersion
                            ? 'installed'
                            : 'idle'
                      }
                      onInstall={() => onInstall(version.id)}
                    />
                  </ItemActions>
                </Item>
              ))}
            </ItemGroup>
          )}
        </QueryState>
      </div>
    </ScrollArea>
  );
}
