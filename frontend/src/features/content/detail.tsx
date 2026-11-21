import {
  ClockCounterClockwiseIcon,
  DownloadSimpleIcon,
  HeartIcon,
  PlusIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';

import type { ContentKind } from '@/api';
import { DetailHero } from '@/components/detail-hero';
import { Empty } from '@/components/empty';
import { contentIcon, contentKindLabel } from '@/components/icons';
import { Markdown } from '@/components/markdown';
import { OfflineState } from '@/components/offline-state';
import { CardGridSkeleton } from '@/components/skeleton';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { SourceBadge } from '@/features/content/components';
import {
  ContentInstallDialog,
  ModpackInstallDialog,
} from '@/features/content/install';
import { kindInfo } from '@/features/shared/content/lib';
import { agoLabel, compact } from '@/lib/format';
import { m } from '@/paraglide/messages.js';
import { contentQueries } from '@/queries/content';
import { useOffline } from '@/queries/net';

export type ProjectTab = 'description' | 'versions';

export function ProjectDetailPage({
  kind,
  id,
  source = '',
  pinnedVersion,
  tab,
  onTabChange,
}: {
  kind: ContentKind;
  id: string;
  source?: string;
  pinnedVersion?: string;
  tab: ProjectTab;
  onTabChange: (tab: ProjectTab) => void;
}) {
  const offline = useOffline();
  const project = useQuery(contentQueries.project(id, source));
  const versions = useQuery(contentQueries.versions({ project: id, source }));
  const [installOpen, setInstallOpen] = useState(false);

  if (project.isPending) {
    return <div className="p-6 text-xs text-muted-foreground">…</div>;
  }
  if (offline && !project.data) {
    return (
      <div className="p-6">
        <OfflineState />
      </div>
    );
  }
  if (!project.data || project.data.kind !== kind) {
    return (
      <div className="p-6">
        <Empty icon={WarningCircleIcon}>
          {m['content.browse.project_missing']()}
        </Empty>
      </div>
    );
  }

  const p = project.data;
  const parent = kindInfo[kind];

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        parentLabel={parent.label()}
        parentTo="/browse/$kind"
        parentParams={{ kind: parent.slug }}
        parentSearch={{ source: p.source }}
        icon={contentIcon(p.kind)}
        iconUrl={p.iconUrl || undefined}
        iconSource={p.source}
        name={p.title}
        badges={
          <>
            <Badge variant="secondary">{contentKindLabel[p.kind]()}</Badge>
            <SourceBadge source={p.source} />
            {p.author && (
              <span className="text-xs text-muted-foreground">
                {m['content.browse.by_author']({ name: p.author })}
              </span>
            )}
          </>
        }
        actions={
          <Button
            data-icon="inline-start"
            className="bg-ember text-ember-foreground hover:bg-ember/90"
            onClick={() => setInstallOpen(true)}
          >
            <PlusIcon weight="bold" />
            {m['app.action.install']()}
          </Button>
        }
      />

      <Tabs
        value={tab}
        onValueChange={(value) => onTabChange(value as ProjectTab)}
        className="min-h-0 flex-1 gap-0 p-0"
      >
        <TabsList variant="line" className="h-auto gap-6 px-5">
          <TabsTrigger value="description">
            {m['app.label.description']()}
          </TabsTrigger>
          <TabsTrigger value="versions">
            {m['app.label.versions']()}
          </TabsTrigger>
        </TabsList>

        <TabsContent value="description" className="p-5">
          <div className="grid gap-6 lg:grid-cols-[1fr_260px]">
            <Markdown className="max-w-2xl" source={p.source}>
              {p.body || p.description}
            </Markdown>

            <aside className="space-y-4">
              <div className="divide-y divide-border border border-border p-3">
                <div className="flex items-center gap-2 pb-2 text-xs text-muted-foreground">
                  <DownloadSimpleIcon className="size-4" />
                  {m['content.browse.downloads']({
                    count: compact(p.downloads),
                  })}
                </div>
                <div className="flex items-center gap-2 py-2 text-xs text-muted-foreground">
                  <HeartIcon className="size-4" />
                  {m['content.browse.followers']({ count: compact(p.follows) })}
                </div>
              </div>

              {p.categories.length > 0 && (
                <div>
                  <h3 className="mb-2 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
                    {m['app.label.categories']()}
                  </h3>
                  <div className="flex flex-wrap gap-1.5">
                    {p.categories.map((c) => (
                      <Badge key={c} variant="secondary">
                        {c}
                      </Badge>
                    ))}
                  </div>
                </div>
              )}
            </aside>
          </div>
        </TabsContent>

        <TabsContent value="versions" className="flex flex-col p-5">
          {versions.isPending ? (
            <CardGridSkeleton
              grid="divide-y divide-border border border-border"
              count={6}
              card="h-14"
            />
          ) : (versions.data ?? []).length === 0 ? (
            <Empty className="flex-1" icon={ClockCounterClockwiseIcon}>
              {m['content.no_versions']()}
            </Empty>
          ) : (
            <div className="divide-y divide-border border border-border">
              {(versions.data ?? []).map((v) => (
                <div key={v.id} className="flex items-center gap-3 px-3 py-2.5">
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-2">
                      <span className="text-sm">{v.versionNumber}</span>
                      {v.channel !== 'release' && (
                        <Badge
                          variant="outline"
                          className="text-[10px] capitalize"
                        >
                          {v.channel}
                        </Badge>
                      )}
                    </div>
                    <div className="font-mono text-[11px] text-muted-foreground">
                      {v.loaders.join(', ')} · {v.gameVersions.join(', ')} ·{' '}
                      {agoLabel(Date.parse(v.datePublished) / 1000)}
                    </div>
                  </div>
                  <Button
                    variant="outline"
                    size="sm"
                    data-icon="inline-start"
                    onClick={() => setInstallOpen(true)}
                  >
                    <PlusIcon weight="bold" />
                    {m['app.action.install']()}
                  </Button>
                </div>
              ))}
            </div>
          )}
        </TabsContent>
      </Tabs>

      {/* A modpack builds an entry rather than going into one, so it gets its
          own dialog instead of the shared content one. */}
      {p.kind === 'modpack' ? (
        <ModpackInstallDialog
          project={p}
          pinnedVersion={pinnedVersion}
          open={installOpen}
          onOpenChange={setInstallOpen}
        />
      ) : (
        <ContentInstallDialog
          project={p}
          pinnedVersion={pinnedVersion}
          open={installOpen}
          onOpenChange={setInstallOpen}
        />
      )}
    </div>
  );
}
