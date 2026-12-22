import { CubeIcon, ShuffleIcon } from '@phosphor-icons/react';
import { type ReactNode, useState } from 'react';

import type { IconChoice } from '@/api/instance';
import { Thumbnail } from '@/components/thumbnail';
import { TilePreview, type TileSubject } from '@/components/tile-preview';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { randomIcon } from '../model/icon';
import { IconEditor } from './icon-editor';
import { IconEditTrigger } from './icon-picker';
import { GeneratedThumbnail } from './instance-icon';

export function CreateStage({
  icon,
  subject,
  onIcon,
  children,
}: {
  icon: IconChoice | null;
  subject: TileSubject;
  onIcon: (icon: IconChoice | null) => void;
  children: ReactNode;
}) {
  const [editing, setEditing] = useState(false);
  const image = icon?.kind === 'image' ? icon.png : null;
  const generated = icon?.kind === 'generated' ? icon : undefined;

  return (
    <div className="flex min-h-0 flex-col border-r border-border bg-background">
      <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-3 px-6 py-8">
        <TilePreview subject={subject}>
          <IconEditTrigger
            className="block size-full"
            onClick={() => setEditing(true)}
          >
            {generated ? (
              <GeneratedThumbnail
                icon={generated}
                size="full"
                className="ring-0"
              />
            ) : (
              <Thumbnail
                icon={CubeIcon}
                src={image}
                size="full"
                className="bg-transparent ring-0"
              />
            )}
          </IconEditTrigger>
        </TilePreview>
        <div className="flex gap-1 text-muted-foreground">
          <Button
            type="button"
            variant="ghost"
            size="sm"
            onClick={() => onIcon(randomIcon(generated))}
          >
            <ShuffleIcon data-icon="inline-start" />
            {m['app.instances.icon.shuffle']()}
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="sm"
            onClick={() => setEditing(true)}
          >
            {m['app.instances.icon.edit']()}
          </Button>
        </div>
        <div className="mt-1 w-full">{children}</div>
      </div>
      <IconEditor
        open={editing}
        onOpenChange={setEditing}
        icon={icon}
        image={image}
        subject={subject}
        onSave={onIcon}
      />
    </div>
  );
}
