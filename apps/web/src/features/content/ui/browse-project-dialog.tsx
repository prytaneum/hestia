import {
  ArrowSquareOutIcon,
  BookOpenIcon,
  BugIcon,
  ChatsCircleIcon,
  CodeIcon,
  GlobeIcon,
  type Icon,
} from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import type { Project } from '@/api/content';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { RichText } from '@/components/rich-text';
import { Thumbnail } from '@/components/thumbnail';
import { Badge } from '@/components/ui/badge';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from '@/components/ui/dialog';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemGroup,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Skeleton } from '@/components/ui/skeleton';
import { formatCount, formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { kindIcon, kindSingular, providerLabel } from '../model/kinds';
import { useProjectDetails } from '../queries/browse';

type LinkKey = 'sourceUrl' | 'issuesUrl' | 'wikiUrl' | 'discordUrl';

const LINKS: [LinkKey, Icon, () => string][] = [
  ['sourceUrl', CodeIcon, m['app.content.details.source']],
  ['issuesUrl', BugIcon, m['app.content.details.issues']],
  ['wikiUrl', BookOpenIcon, m['app.content.details.wiki']],
  ['discordUrl', ChatsCircleIcon, m['app.content.details.discord']],
];

export function ProjectDialog({
  project,
  action,
  onClose,
}: {
  project: Project | null;
  action: ReactNode;
  onClose: () => void;
}) {
  return (
    <Dialog
      open={project !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
    >
      <DialogContent className="flex h-[min(780px,calc(100dvh-4rem))] flex-col gap-0 overflow-hidden p-0 sm:max-w-5xl">
        {project && <ProjectView project={project} action={action} />}
      </DialogContent>
    </Dialog>
  );
}

function ProjectView({
  project,
  action,
}: {
  project: Project;
  action: ReactNode;
}) {
  const details = useProjectDetails(project.provider, project.id, true);
  const KindIcon = kindIcon[project.kind];

  return (
    <>
      <header className="flex items-start gap-4 border-b border-border p-6 pr-12">
        {project.iconUrl ? (
          <img
            src={project.iconUrl}
            alt=""
            className="size-16 shrink-0 bg-muted object-cover ring-1 ring-border"
          />
        ) : (
          <Thumbnail icon={KindIcon} size="2xl" />
        )}
        <div className="flex min-w-0 flex-1 flex-col gap-1.5">
          <div className="flex flex-wrap items-baseline gap-x-2">
            <DialogTitle>{project.title}</DialogTitle>
            {project.author && (
              <span className="text-xs text-muted-foreground">
                {m['app.content.by_author']({ author: project.author })}
              </span>
            )}
          </div>
          <DialogDescription className="line-clamp-2">
            {project.summary}
          </DialogDescription>
          <div className="flex flex-wrap gap-1.5">
            <Badge variant="outline">{kindSingular[project.kind]()}</Badge>
            {details.data?.categories.map((category) => (
              <Badge key={category} variant="secondary">
                {category}
              </Badge>
            ))}
          </div>
        </div>
        <div className="shrink-0">{action}</div>
      </header>
      <div className="flex min-h-0 flex-1">
        <ScrollArea className="min-h-0 min-w-0 flex-1">
          <div className="p-6">
            <QueryState
              query={details}
              isEmpty={(data) => data.body.trim() === ''}
              pending={
                <div className="flex flex-col gap-2">
                  <Skeleton className="h-4 w-3/4" />
                  <Skeleton className="h-4 w-1/2" />
                  <Skeleton className="h-48" />
                </div>
              }
              empty={
                <EmptyState
                  icon={<KindIcon />}
                  description={m['app.content.details.empty']()}
                />
              }
            >
              {(data) => (
                <RichText
                  source={data.body}
                  format={data.format}
                  base={project.url}
                />
              )}
            </QueryState>
          </div>
        </ScrollArea>
        <aside className="w-64 shrink-0 border-l border-border">
          <ScrollArea className="h-full">
            <div className="flex flex-col gap-6 p-5">
              <Section title={m['app.content.details.links']()}>
                <ItemGroup>
                  <ExternalLink
                    href={project.url}
                    icon={GlobeIcon}
                    label={providerLabel[project.provider]()}
                  />
                  {details.data &&
                    LINKS.map(([key, icon, label]) => {
                      const href = details.data[key];
                      return href ? (
                        <ExternalLink
                          key={key}
                          href={href}
                          icon={icon}
                          label={label()}
                        />
                      ) : null;
                    })}
                </ItemGroup>
              </Section>
              <Section title={m['app.content.details.info']()}>
                <dl className="flex flex-col gap-2 text-xs">
                  <Fact
                    label={m['app.content.details.downloads']()}
                    value={formatCount(project.downloads)}
                  />
                  {details.data?.followers != null && (
                    <Fact
                      label={m['app.content.details.followers']()}
                      value={formatCount(details.data.followers)}
                    />
                  )}
                  {details.data?.updated && (
                    <Fact
                      label={m['app.content.details.updated']()}
                      value={formatRelative(details.data.updated)}
                    />
                  )}
                  {details.data?.license && (
                    <Fact
                      label={m['app.content.details.license']()}
                      value={details.data.license}
                    />
                  )}
                  <Fact
                    label={m['app.content.details.platform']()}
                    value={providerLabel[project.provider]()}
                  />
                </dl>
              </Section>
            </div>
          </ScrollArea>
        </aside>
      </div>
    </>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-2">
      <h3 className="text-xs font-medium text-muted-foreground">{title}</h3>
      {children}
    </section>
  );
}

function Fact({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-baseline justify-between gap-3">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="truncate text-right font-medium">{value}</dd>
    </div>
  );
}

function ExternalLink({
  href,
  icon: LinkIcon,
  label,
}: {
  href: string;
  icon: Icon;
  label: string;
}) {
  return (
    <Item
      size="xs"
      render={<a href={href} target="_blank" rel="noopener noreferrer" />}
    >
      <ItemMedia variant="icon">
        <LinkIcon />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>{label}</ItemTitle>
      </ItemContent>
      <ItemActions>
        <ArrowSquareOutIcon className="text-muted-foreground" />
      </ItemActions>
    </Item>
  );
}
