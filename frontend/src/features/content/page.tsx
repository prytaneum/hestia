import {
  MagnifyingGlassIcon,
  PuzzlePieceIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useCallback, useMemo } from 'react';

import { type ContentKind, errorHint, errorMessage } from '@/api';
import { FilterMenu } from '@/components/controls/filter-menu';
import { Empty } from '@/components/layout/empty';
import { OfflineState } from '@/components/layout/offline-state';
import { Page } from '@/components/layout/page';
import { useSearch } from '@/components/layout/search-context';
import { CardGridSkeleton } from '@/components/layout/skeleton';
import {
  ContentCard,
  ResultGrid,
  sourceGroup,
  useSourceOptions,
} from '@/features/content/components';
import { mergeHits } from '@/features/content/lib';
import { anchor, useAutoTour } from '@/features/onboarding';
import { KindChips } from '@/features/shared/content/components';
import { contentKinds, kindInfo } from '@/features/shared/content/lib';
import { m } from '@/paraglide/messages.js';
import { contentQueries, isContentUrl } from '@/queries/content';
import { useOffline } from '@/queries/net';

const GRID = 'grid grid-cols-1 gap-3 xl:grid-cols-2';

export function BrowsePage({
  kind,
  source = '',
  onSourceChange,
}: {
  kind?: ContentKind;
  source?: string;
  onSourceChange?: (source: string) => void;
}) {
  const { query } = useSearch();
  const q = query.trim();
  const offline = useOffline();
  useAutoTour('browse');
  const sources = useSourceOptions(kind, source);
  const catalogued = useSourceOptions(undefined, '').list;
  const browsable =
    catalogued.length === 0
      ? contentKinds
      : contentKinds.filter((k) => catalogued.some((s) => s.kinds.includes(k)));
  const sourceParam = source ? { source } : {};

  const navigate = useNavigate();
  const goToKind = (next?: ContentKind) =>
    next
      ? navigate({
          to: '/browse/$kind',
          params: { kind: kindInfo[next].slug },
          search: sourceParam,
        })
      : navigate({ to: '/browse', search: sourceParam });

  const url = isContentUrl(q) ? q : '';
  const link = useQuery(contentQueries.url(url));

  const kinds = kind ? [kind] : browsable;
  const search = useInfiniteQuery({
    ...contentQueries.searchPaged(kinds, q, sources.active),
    enabled: !url,
  });
  const { fetchNextPage, hasNextPage, isFetchingNextPage } = search;

  const hits = useMemo(
    () => mergeHits(search.data?.pages),
    [search.data?.pages],
  );

  const growFeed = useCallback(() => {
    fetchNextPage();
  }, [fetchNextPage]);

  return (
    <Page
      title={m['app.nav.browse']()}
      subtitle={m['content.browse.subtitle']()}
      search
      searchPlaceholder={m['app.search.content_or_link']()}
      actions={
        <FilterMenu
          groups={[
            sourceGroup(sources.list, sources.active, (next) =>
              onSourceChange?.(next),
            ),
          ]}
        />
      }
      skeleton={<CardGridSkeleton grid={GRID} count={8} card="h-24" />}
    >
      <div className="flex h-full flex-col">
        <div className="mb-5 shrink-0" {...anchor('browse-kinds')}>
          <KindChips kinds={browsable} kind={kind} onKindChange={goToKind} />
        </div>
        <div className="min-h-0 flex-1">
          {offline ? (
            <OfflineState className="h-full" />
          ) : sources.none ? (
            <Empty className="h-full" icon={PuzzlePieceIcon}>
              {m['content.browse.no_source']()}
            </Empty>
          ) : url ? (
            link.isPending ? (
              <CardGridSkeleton grid={GRID} count={1} card="h-24" />
            ) : link.data ? (
              <div className={GRID}>
                <ContentCard
                  project={link.data.project}
                  pinnedVersion={link.data.versionId || undefined}
                />
              </div>
            ) : (
              <Empty
                className="h-full"
                icon={WarningCircleIcon}
                tone="destructive"
                description={errorHint(link.error) || undefined}
              >
                {errorMessage(link.error)}
              </Empty>
            )
          ) : search.isPending ? (
            <CardGridSkeleton grid={GRID} count={8} card="h-24" />
          ) : hits.length === 0 ? (
            <Empty className="h-full" icon={MagnifyingGlassIcon}>
              {m['content.browse.nothing_matches']()}
            </Empty>
          ) : (
            <ResultGrid
              hits={hits}
              hasMore={hasNextPage}
              loadingMore={isFetchingNextPage}
              onReachEnd={growFeed}
            />
          )}
        </div>
      </div>
    </Page>
  );
}
