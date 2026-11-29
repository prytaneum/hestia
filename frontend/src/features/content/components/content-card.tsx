import { DownloadSimpleIcon, HeartIcon, PlusIcon } from '@phosphor-icons/react';
import { createLink } from '@tanstack/react-router';
import { motion } from 'motion/react';
import { useState } from 'react';
import type { ContentProject } from '@/api';
import { contentIcon, contentKindLabel } from '@/components/icons';
import { ListingCard } from '@/components/listing-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  ContentInstallDialog,
  ModpackInstallDialog,
} from '@/features/content/install';
import { kindInfo } from '@/features/shared/content/lib';
import { compact } from '@/lib/format';
import { listItem } from '@/lib/motion';
import { m } from '@/paraglide/messages.js';

const MotionLink = createLink(motion.a);

export const projectRef = (p: Pick<ContentProject, 'slug' | 'id'>) =>
  p.slug || p.id;

export const selectionKey = (
  p: Pick<ContentProject, 'source' | 'slug' | 'id'>,
) => `${p.source}:${projectRef(p)}`;

export function ContentCard({
  project,
  pinnedVersion,
}: {
  project: ContentProject;
  pinnedVersion?: string;
}) {
  const Icon = contentIcon(project.kind);
  const [installing, setInstalling] = useState(false);

  return (
    <>
      <MotionLink
        variants={listItem}
        to="/browse/$kind/$id"
        params={{ kind: kindInfo[project.kind].slug, id: projectRef(project) }}
        search={{
          source: project.source,
          ...(pinnedVersion ? { version: pinnedVersion } : {}),
        }}
        className="group block outline-none focus-visible:ring-1 focus-visible:ring-ring"
      >
        <ListingCard
          icon={Icon}
          image={project.iconUrl}
          source={project.source}
          title={project.title}
          author={project.author}
          badges={
            <Badge variant="secondary">
              {contentKindLabel[project.kind]()}
            </Badge>
          }
          description={project.description}
          meta={
            <>
              <span className="inline-flex items-center gap-1">
                <DownloadSimpleIcon className="size-3.5" />
                {compact(project.downloads)}
              </span>
              <span className="inline-flex items-center gap-1">
                <HeartIcon className="size-3.5" />
                {compact(project.follows)}
              </span>
              <span className="truncate">{project.categories.join(', ')}</span>
            </>
          }
          action={
            <Button
              size="xs"
              variant="outline"
              data-icon="inline-start"
              onClick={(e) => {
                e.preventDefault();
                setInstalling(true);
              }}
            >
              <PlusIcon weight="bold" />
              {m['app.action.install']()}
            </Button>
          }
        />
      </MotionLink>

      {project.kind === 'modpack' ? (
        <ModpackInstallDialog
          project={project}
          pinnedVersion={pinnedVersion}
          open={installing}
          onOpenChange={setInstalling}
        />
      ) : (
        <ContentInstallDialog
          project={project}
          pinnedVersion={pinnedVersion}
          open={installing}
          onOpenChange={setInstalling}
        />
      )}
    </>
  );
}
