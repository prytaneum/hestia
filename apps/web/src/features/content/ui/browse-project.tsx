import { lazy, type ReactNode, Suspense } from 'react';

import type { Project } from '@/api/content';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Thumbnail } from '@/components/thumbnail';
import { Badge } from '@/components/ui/badge';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { m } from '@/paraglide/messages.js';

import { kindIcon, kindSingular } from '../model/kinds';
import { useProjectDetails } from '../queries/browse';

const RichText = lazy(async () => ({
  default: (await import('@/components/rich-text')).RichText,
}));

export function ProjectView({
  catalog,
  project,
  showKind,
  action,
  versions,
}: {
  catalog: string | null;
  project: Project;
  showKind: boolean;
  action: ReactNode;
  versions: ReactNode;
}) {
  return (
    <div className="flex h-full flex-col">
      <header className="flex items-start gap-4 px-6 pt-5 pb-4">
        <Thumbnail
          icon={kindIcon[project.kind]}
          src={project.iconUrl}
          size="2xl"
        />
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <div className="flex flex-wrap items-baseline gap-x-2 gap-y-1">
            <h2 className="text-base font-semibold">{project.title}</h2>
            {project.author && (
              <span className="text-xs text-muted-foreground">
                {m['app.content.by_author']({ author: project.author })}
              </span>
            )}
            {showKind && (
              <Badge variant="secondary">{kindSingular[project.kind]()}</Badge>
            )}
          </div>
          <p className="line-clamp-3 text-xs/relaxed text-muted-foreground">
            {project.summary}
          </p>
        </div>
        {action}
      </header>
      {versions ? (
        <Tabs defaultValue="description" className="min-h-0 flex-1 gap-0">
          <TabsList
            variant="line"
            className="w-full shrink-0 justify-start border-b px-5"
          >
            <TabsTrigger value="description" className="flex-none">
              {m['app.content.details.description']()}
            </TabsTrigger>
            <TabsTrigger value="versions" className="flex-none">
              {m['app.content.versions']()}
            </TabsTrigger>
          </TabsList>
          <TabsContent value="description" className="min-h-0">
            <Description catalog={catalog} project={project} />
          </TabsContent>
          <TabsContent value="versions" className="min-h-0">
            {versions}
          </TabsContent>
        </Tabs>
      ) : (
        <div className="min-h-0 flex-1 border-t">
          <Description catalog={catalog} project={project} />
        </div>
      )}
    </div>
  );
}

function Description({
  catalog,
  project,
}: {
  catalog: string | null;
  project: Project;
}) {
  const details = useProjectDetails(catalog, project);
  const KindIcon = kindIcon[project.kind];

  return (
    <ScrollArea className="h-full">
      <div className="px-6 py-5">
        <QueryState
          query={details}
          isEmpty={(data) => data.body.trim() === ''}
          pending={<DescriptionPending />}
          empty={
            <EmptyState
              icon={<KindIcon />}
              description={m['app.content.details.empty']()}
            />
          }
        >
          {(data) => (
            <Suspense fallback={<DescriptionPending />}>
              <RichText
                source={data.body}
                format={data.format}
                base={project.url}
              />
            </Suspense>
          )}
        </QueryState>
      </div>
    </ScrollArea>
  );
}

function DescriptionPending() {
  return (
    <div className="flex flex-col gap-2">
      <Skeleton className="h-4 w-3/4" />
      <Skeleton className="h-4 w-1/2" />
      <Skeleton className="h-48" />
    </div>
  );
}
