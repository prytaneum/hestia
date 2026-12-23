import {
  CaretDownIcon,
  KeyIcon,
  MagnifyingGlassIcon,
  XIcon,
} from '@phosphor-icons/react';
import type { ReactNode, RefObject } from 'react';

import type {
  ContentKind,
  Project,
  ProviderId,
  ProviderInfo,
  SearchQuery,
  Sort,
} from '@/api/content';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
} from '@/components/ui/input-group';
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

import {
  type ActiveFilter,
  type BrowseFilters,
  sortLabel,
} from '../model/filters';
import type { ContentHost } from '../model/host';
import { kindLabel, kindSingular, providerLabel } from '../model/kinds';
import { useSearch } from '../queries/browse';
import { projectKey } from '../queries/installs';
import { ContentMedia } from './content-media';

const SEARCH_DELAY_MS = 300;
const ROW_ESTIMATE = 76;
const MAX_ALTERNATIVES = 3;
const SKELETON_KEYS = ['a', 'b', 'c', 'd', 'e'];

export function BrowseView({
  searchRef,
  kinds,
  offering,
  provider,
  onProviderChange,
  unavailable,
  blocked,
  text,
  onTextChange,
  query,
  onSortChange,
  shown,
  scope,
  applied,
  showApplied,
  onFiltersChange,
  onClear,
  actionFor,
  onOpen,
}: {
  searchRef: RefObject<HTMLInputElement | null>;
  kinds: readonly ContentKind[];
  offering: ProviderInfo[];
  provider: ProviderInfo | undefined;
  onProviderChange: (id: ProviderId) => void;
  unavailable: string | undefined;
  blocked: ContentHost['unavailable'];
  text: string;
  onTextChange: (text: string) => void;
  query: Pick<SearchQuery, 'target' | 'sort' | 'categories' | 'environment'>;
  onSortChange: (sort: Sort) => void;
  shown: (project: Project) => boolean;
  scope: string | null;
  applied: ActiveFilter[];
  showApplied: boolean;
  onFiltersChange: (filters: BrowseFilters) => void;
  onClear: () => void;
  actionFor: (project: Project) => ReactNode;
  onOpen: (project: Project) => void;
}) {
  const debounced = useDebounced(text, SEARCH_DELAY_MS);
  const single = kinds.length === 1 ? kinds[0] : null;
  const search = useSearch(
    {
      ...query,
      provider: provider?.id ?? '',
      kinds: kinds.filter((kind) => provider?.kinds.includes(kind)),
      text: debounced,
    },
    provider !== undefined && unavailable === undefined,
    shown,
  );
  const ready = (item: ProviderInfo) => item.available && !blocked?.[item.id];
  const name = provider ? providerLabel(provider.id) : '';
  const alternatives = offering
    .filter((item) => item.id !== provider?.id && ready(item))
    .slice(0, MAX_ALTERNATIVES);

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <InputGroup className="h-9">
        {offering.length > 1 && provider && (
          <InputGroupAddon className="h-full p-0 has-[>button]:ml-0">
            <DropdownMenu>
              <DropdownMenuTrigger
                render={
                  <Button
                    variant="ghost"
                    className="h-full border-r-input px-3 text-foreground"
                    aria-label={`${m['app.content.source']()}: ${name}`}
                  />
                }
              >
                <span className="max-w-32 truncate">{name}</span>
                <CaretDownIcon data-icon="inline-end" />
              </DropdownMenuTrigger>
              <DropdownMenuContent align="start" className="w-72">
                <DropdownMenuRadioGroup
                  value={provider.id}
                  onValueChange={onProviderChange}
                >
                  {offering.map((item) => (
                    <DropdownMenuRadioItem
                      key={item.id}
                      value={item.id}
                      closeOnClick
                    >
                      <span className="flex-1 truncate">
                        {providerLabel(item.id)}
                      </span>
                      {!ready(item) && (
                        <span className="text-muted-foreground">
                          {m['app.content.needs_key']()}
                        </span>
                      )}
                    </DropdownMenuRadioItem>
                  ))}
                </DropdownMenuRadioGroup>
              </DropdownMenuContent>
            </DropdownMenu>
          </InputGroupAddon>
        )}
        <InputGroupInput
          ref={searchRef}
          type="search"
          className="h-full px-3!"
          placeholder={m['app.content.search_on']({ provider: name })}
          aria-label={m['app.content.search_on']({ provider: name })}
          value={text}
          onChange={(event) => onTextChange(event.target.value)}
        />
      </InputGroup>
      {provider && !unavailable && (
        <div className="flex h-7 items-center justify-between gap-3">
          <span className="truncate text-xs text-muted-foreground">
            {scope &&
              (single
                ? m['app.content.scope']({
                    kind: kindLabel[single](),
                    target: scope,
                  })
                : m['app.content.scope_all']({ target: scope }))}
          </span>
          <SortMenu
            sorts={provider.sorts}
            value={query.sort}
            onChange={onSortChange}
          />
        </div>
      )}
      {showApplied && !unavailable && applied.length > 0 && (
        <div className="flex flex-wrap items-center gap-1.5">
          {applied.map((filter) => (
            <Button
              key={filter.id}
              variant="secondary"
              size="sm"
              aria-label={m['app.content.filter_remove']({
                name: filter.label,
              })}
              onClick={() => onFiltersChange(filter.without)}
            >
              {filter.label}
              <XIcon data-icon="inline-end" />
            </Button>
          ))}
          <Button
            variant="ghost"
            size="sm"
            className="text-muted-foreground"
            onClick={onClear}
          >
            {m['app.content.filters_clear']()}
          </Button>
        </div>
      )}
      {unavailable ? (
        <EmptyState icon={<KeyIcon />} description={unavailable} />
      ) : (
        <QueryState
          query={search}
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
              title={
                debounced.trim()
                  ? m['app.content.empty.text']({
                      text: debounced.trim(),
                      provider: name,
                    })
                  : m['app.content.empty.any']({ provider: name })
              }
              description={[
                applied.length > 0
                  ? m['app.content.empty.filters']()
                  : scope && m['app.content.empty.scope']({ target: scope }),
                alternatives.length > 0 && m['app.content.empty.source'](),
              ]
                .filter(Boolean)
                .join(' ')}
              action={
                (applied.length > 0 || alternatives.length > 0) && (
                  <>
                    {applied.length > 0 && (
                      <Button variant="outline" size="sm" onClick={onClear}>
                        {m['app.content.filters_clear']()}
                      </Button>
                    )}
                    {alternatives.map((item) => (
                      <Button
                        key={item.id}
                        variant="outline"
                        size="sm"
                        onClick={() => onProviderChange(item.id)}
                      >
                        {m['app.content.search_on']({
                          provider: providerLabel(item.id),
                        })}
                      </Button>
                    ))}
                  </>
                )
              }
            />
          }
        >
          {(items) => (
            <VirtualList
              items={items}
              getKey={(project) => projectKey(project.provider, project.id)}
              estimateSize={ROW_ESTIMATE}
              onEndReached={search.loadMore}
              footer={
                search.isLoadingMore ? (
                  <div className="flex items-center justify-center gap-2 py-3 text-xs text-muted-foreground">
                    <Spinner />
                    {m['app.content.loading_more']()}
                  </div>
                ) : (
                  search.moreError && (
                    <div className="flex items-center justify-center gap-3 py-3">
                      <ErrorText error={search.moreError} />
                      <Button
                        variant="outline"
                        size="sm"
                        onClick={search.retryMore}
                      >
                        {m['app.action.retry']()}
                      </Button>
                    </div>
                  )
                )
              }
              renderItem={(project) => (
                <ProjectRow
                  project={project}
                  showKind={single === null}
                  action={actionFor(project)}
                  onOpen={() => onOpen(project)}
                />
              )}
            />
          )}
        </QueryState>
      )}
    </div>
  );
}

function SortMenu({
  sorts,
  value,
  onChange,
}: {
  sorts: Sort[];
  value: Sort;
  onChange: (sort: Sort) => void;
}) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={<Button variant="ghost" size="sm" className="-mr-1.5" />}
      >
        <span className="font-normal text-muted-foreground">
          {m['app.content.sort.label']()}
        </span>
        {sortLabel[value]()}
        <CaretDownIcon data-icon="inline-end" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-48">
        <DropdownMenuGroup>
          <DropdownMenuRadioGroup value={value} onValueChange={onChange}>
            {sorts.map((sort) => (
              <DropdownMenuRadioItem key={sort} value={sort} closeOnClick>
                {sortLabel[sort]()}
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function ProjectRow({
  project,
  showKind,
  action,
  onOpen,
}: {
  project: Project;
  showKind: boolean;
  action: ReactNode;
  onOpen: () => void;
}) {
  const downloads = m['app.content.downloads']({
    count: formatCount(project.downloads),
  });
  return (
    <div className="flex items-center gap-2 pr-3 hover:bg-muted/50">
      <Item
        size="sm"
        className="min-w-0 flex-1 flex-nowrap text-left"
        render={<button type="button" onClick={onOpen} />}
      >
        <ContentMedia src={project.iconUrl} kind={project.kind} />
        <ItemContent className="min-w-0">
          <ItemTitle className="max-w-full">
            <span className="truncate">
              {project.title}
              {project.author && (
                <span className="font-normal text-muted-foreground">
                  {' '}
                  {m['app.content.by_author']({ author: project.author })}
                </span>
              )}
            </span>
          </ItemTitle>
          <ItemDescription className="line-clamp-1">
            {project.summary}
          </ItemDescription>
          <span className="text-[11px] text-muted-foreground">
            {showKind
              ? `${kindSingular[project.kind]()} · ${downloads}`
              : downloads}
          </span>
        </ItemContent>
      </Item>
      {action}
    </div>
  );
}
