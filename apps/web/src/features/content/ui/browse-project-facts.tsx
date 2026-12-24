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
import {
  Item,
  ItemActions,
  ItemContent,
  ItemGroup,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { formatCount, formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { useProjectDetails } from '../queries/browse';
import { useProviderName } from '../queries/providers';

type LinkKey = 'sourceUrl' | 'issuesUrl' | 'wikiUrl' | 'discordUrl';

const LINKS: [LinkKey, Icon, () => string][] = [
  ['sourceUrl', CodeIcon, m['app.content.details.source']],
  ['issuesUrl', BugIcon, m['app.content.details.issues']],
  ['wikiUrl', BookOpenIcon, m['app.content.details.wiki']],
  ['discordUrl', ChatsCircleIcon, m['app.content.details.discord']],
];

export function ProjectFacts({
  catalog,
  project,
}: {
  catalog: string | null;
  project: Project;
}) {
  const details = useProjectDetails(catalog, project).data;
  const providerName = useProviderName(catalog);

  return (
    <div className="flex flex-col gap-5 px-4 py-3">
      <Section title={m['app.content.details.info']()}>
        <dl className="flex flex-col gap-2 text-xs">
          <Fact
            label={m['app.content.details.downloads']()}
            value={formatCount(project.downloads)}
          />
          {details?.followers != null && (
            <Fact
              label={m['app.content.details.followers']()}
              value={formatCount(details.followers)}
            />
          )}
          {details?.updated && (
            <Fact
              label={m['app.content.details.updated']()}
              value={formatRelative(details.updated)}
            />
          )}
          {details?.license && (
            <Fact
              label={m['app.content.details.license']()}
              value={details.license}
            />
          )}
        </dl>
      </Section>
      {details && details.categories.length > 0 && (
        <Section title={m['app.content.categories']()}>
          <p className="text-xs/relaxed">{details.categories.join(', ')}</p>
        </Section>
      )}
      <Section title={m['app.content.details.links']()}>
        <ItemGroup className="-mx-2.5 w-auto gap-0!">
          <ExternalLink
            href={project.url}
            icon={GlobeIcon}
            label={providerName(project.provider)}
          />
          {details &&
            LINKS.map(([key, icon, label]) => {
              const href = details[key];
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
    </div>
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
      <dt className="shrink-0 text-muted-foreground">{label}</dt>
      <dd className="min-w-0 truncate text-right font-medium" title={value}>
        {value}
      </dd>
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
