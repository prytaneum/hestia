import {
  CheckCircleIcon,
  DownloadSimpleIcon,
  KeyIcon,
  MagnifyingGlassIcon,
} from '@phosphor-icons/react';
import { type ReactNode, useMemo, useState } from 'react';

import {
  type ContentFile,
  type ContentKind,
  type Environment,
  type Folder,
  type InstallRequest,
  type Project,
  type ProviderId,
  SORTS,
} from '@/api/content';
import { EmptyState } from '@/components/empty-state';
import { OptionSelect } from '@/components/option-select';
import { QueryState } from '@/components/query-state';
import { SearchInput } from '@/components/search-input';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Item,
  ItemContent,
  ItemDescription,
  ItemTitle,
} from '@/components/ui/item';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { VirtualList } from '@/components/virtual-list';
import { useDebounced } from '@/hooks/use-debounced';
import { formatCount } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { DEFAULT_FILTERS, sortLabel } from '../model/filters';
import { type ContentHost, instanceStore } from '../model/host';
import { kindSingular, providerLabel } from '../model/kinds';
import { useSearch } from '../queries/browse';
import { useInstalled } from '../queries/files';
import { projectKey, usePendingInstalls } from '../queries/installs';
import { useProviders } from '../queries/providers';
import { BrowseFilters } from './browse-filters';
import { InstallAction, type InstallState } from './browse-install-action';
import { ProjectDialog } from './browse-project-dialog';
import { BrowseSession } from './browse-session';
import { ContentMedia } from './content-media';

const SEARCH_DELAY_MS = 300;
const ROW_ESTIMATE = 76;
const NO_STORE = instanceStore('');
const SKELETON_KEYS = ['a', 'b', 'c', 'd', 'e'];

export function BrowseView({
  kinds,
  host,
  world,
  since,
  environment = host?.environment,
  packAction = m['app.content.install_pack'](),
  onInstallPack,
  installingPack,
}: {
  kinds: readonly ContentKind[];
  host: ContentHost | null;
  world?: string;
  since: number;
  environment?: Environment;
  packAction?: string;
  onInstallPack?: (project: Project) => void;
  installingPack?: InstallRequest;
}) {
  const offering = (useProviders().data ?? []).filter((provider) =>
    kinds.every((kind) => provider.kinds.includes(kind)),
  );
  const single = kinds.length === 1 ? kinds[0] : null;
  const packs = single === 'modpack';
  const [selectedProvider, setProvider] = useState<ProviderId>('modrinth');
  const info =
    offering.find((provider) => provider.id === selectedProvider) ??
    offering[0];
  const unavailable =
    info &&
    (info.available
      ? host?.unavailable?.[info.id]
      : m['app.content.provider_unavailable']());
  const usable = info !== undefined && unavailable === undefined;
  const [text, setText] = useState('');
  const query = useDebounced(text, SEARCH_DELAY_MS);
  const [filters, setFilters] = useState(() => ({
    ...DEFAULT_FILTERS,
    environment: environment ?? null,
  }));
  const [selected, setSelected] = useState<Project | null>(null);

  const folderOf = (kind: ContentKind): Folder => ({ kind, world });
  const tracked = kinds.filter(
    (kind) => kind !== 'world' && kind !== 'modpack',
  );
  const tracksFiles = host !== null && tracked.length > 0;
  const files = useInstalled(
    host?.store ?? NO_STORE,
    tracksFiles ? tracked.map(folderOf) : [],
  );
  const installed = useMemo(() => {
    const map = new Map<string, ContentFile>();
    for (const file of files.data ?? []) {
      if (file.source) {
        map.set(projectKey(file.source.provider, file.source.projectId), file);
      }
    }
    return map;
  }, [files.data]);
  const pending = usePendingInstalls(host?.store.id ?? '');
  const installing = new Set(pending.map((item) => item.key));
  const stateOf = (key: string): InstallState =>
    installing.has(key)
      ? 'installing'
      : installed.has(key)
        ? 'installed'
        : 'idle';

  const target = packs || !host ? {} : host.target;
  const search = useSearch(
    {
      provider: info?.id ?? selectedProvider,
      kinds: [...kinds],
      text: query,
      target,
      sort: filters.sort,
      categories: single ? filters.categories : [],
      environment: info?.environment ? filters.environment : null,
    },
    usable,
  );
  const projects = search.data?.filter(
    (project) =>
      !filters.hideInstalled ||
      !installed.has(projectKey(project.provider, project.id)),
  );

  const actionFor = (project: Project): ReactNode => {
    if (packs) {
      const installing =
        installingPack?.provider === project.provider &&
        installingPack.projectId === project.id;
      return (
        <Button
          size="sm"
          disabled={!onInstallPack || installingPack !== undefined}
          onClick={() => onInstallPack?.(project)}
        >
          {installing && <Spinner data-icon="inline-start" />}
          {packAction}
        </Button>
      );
    }
    if (!host) return null;
    const key = projectKey(project.provider, project.id);
    return (
      <InstallAction
        project={project}
        folder={folderOf(project.kind)}
        store={host.store}
        target={target}
        state={stateOf(key)}
        installedVersion={installed.get(key)?.source?.versionId}
      />
    );
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <div className="flex items-center gap-2">
        <SearchInput
          value={text}
          onChange={setText}
          placeholder={m['app.content.search']()}
          className="min-w-0 flex-1"
        />
        {offering.length > 1 && info && (
          <OptionSelect
            options={offering.map((provider) => ({
              value: provider.id,
              label: providerLabel(provider.id),
            }))}
            value={info.id}
            onChange={(next) => {
              setProvider(next);
              setFilters((current) => ({ ...current, categories: [] }));
            }}
            className="w-36"
          />
        )}
        <OptionSelect
          options={SORTS.map((value) => ({ value, label: sortLabel[value]() }))}
          value={filters.sort}
          onChange={(sort) => setFilters((current) => ({ ...current, sort }))}
          className="w-44"
        />
        {usable && (
          <BrowseFilters
            kind={single}
            provider={info}
            filters={filters}
            onChange={setFilters}
            canHideInstalled={tracksFiles}
          />
        )}
      </div>
      {unavailable ? (
        <EmptyState icon={<KeyIcon />} description={unavailable} />
      ) : (
        <QueryState
          query={{
            isPending: search.isPending,
            error: search.error,
            data: projects,
          }}
          pending={
            <div className="flex flex-col gap-2">
              {SKELETON_KEYS.map((key) => (
                <Skeleton key={key} className="h-16" />
              ))}
            </div>
          }
          empty={
            <EmptyState
              icon={<MagnifyingGlassIcon />}
              title={m['app.content.no_results']()}
            />
          }
        >
          {(items) => (
            <VirtualList
              items={items}
              getKey={(project) => projectKey(project.provider, project.id)}
              estimateSize={ROW_ESTIMATE}
              onEndReached={() => {
                if (search.hasNextPage && !search.isFetchingNextPage) {
                  search.fetchNextPage();
                }
              }}
              footer={
                search.isFetchingNextPage && (
                  <div className="flex items-center justify-center gap-2 py-3 text-xs text-muted-foreground">
                    <Spinner />
                    {m['app.content.loading_more']()}
                  </div>
                )
              }
              renderItem={(project) => (
                <ProjectRow
                  project={project}
                  showKind={single === null}
                  installed={installed.get(
                    projectKey(project.provider, project.id),
                  )}
                  action={actionFor(project)}
                  onOpen={() => setSelected(project)}
                />
              )}
            />
          )}
        </QueryState>
      )}
      {host && <BrowseSession store={host.store} since={since} />}
      <ProjectDialog
        project={selected}
        action={selected && actionFor(selected)}
        onClose={() => setSelected(null)}
      />
    </div>
  );
}

function ProjectRow({
  project,
  showKind,
  installed,
  action,
  onOpen,
}: {
  project: Project;
  showKind: boolean;
  installed: ContentFile | undefined;
  action: ReactNode;
  onOpen: () => void;
}) {
  return (
    <div className="flex items-center gap-2 pr-3">
      <Item
        size="sm"
        className="min-w-0 flex-1 text-left"
        render={<button type="button" onClick={onOpen} />}
      >
        <ContentMedia src={project.iconUrl} kind={project.kind} />
        <ItemContent className="min-w-0">
          <ItemTitle>
            {project.title}
            {project.author && (
              <span className="font-normal text-muted-foreground">
                {m['app.content.by_author']({ author: project.author })}
              </span>
            )}
          </ItemTitle>
          <ItemDescription>{project.summary}</ItemDescription>
          <div className="flex flex-wrap items-center gap-1.5">
            {showKind && (
              <Badge variant="secondary">{kindSingular[project.kind]()}</Badge>
            )}
            <Badge variant="outline">
              <DownloadSimpleIcon data-icon="inline-start" />
              {m['app.content.downloads']({
                count: formatCount(project.downloads),
              })}
            </Badge>
            {installed?.source && (
              <Badge variant="secondary">
                <CheckCircleIcon data-icon="inline-start" weight="fill" />
                {m['app.content.installed_version']({
                  version: installed.source.version,
                })}
              </Badge>
            )}
          </div>
        </ItemContent>
      </Item>
      {action}
    </div>
  );
}
