import {
  ArrowCounterClockwiseIcon,
  ImageIcon,
  ShuffleIcon,
} from '@phosphor-icons/react';

import type { GeneratedIcon } from '@/api/instance';
import {
  TilePreview,
  type TileSubject,
  TileText,
} from '@/components/tile-preview';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { backgroundStyle, symbolUrl } from '../model/icon';
import type { IconCrop } from '../model/icon-crop';
import { CropImage } from './icon-editor-cropper';

export function IconStage({
  mode,
  design,
  crop,
  subject,
  onShuffle,
  onUndo,
}: {
  mode: 'design' | 'image';
  design: GeneratedIcon;
  crop: IconCrop | null;
  subject: TileSubject;
  onShuffle: () => void;
  onUndo: (() => void) | null;
}) {
  const art =
    mode === 'design' ? (
      <DesignArt design={design} />
    ) : crop ? (
      <CropImage crop={crop} />
    ) : (
      <ImageIcon className="absolute inset-0 m-auto size-1/4 text-muted-foreground" />
    );

  return (
    <div className="flex min-h-0 flex-col border-r border-border bg-background">
      <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-4 px-8">
        <TilePreview subject={subject}>{art}</TilePreview>
        <div
          aria-hidden
          className="flex w-full items-center gap-3 border border-border px-3 py-2.5"
        >
          <div className="relative size-9 shrink-0 overflow-hidden bg-muted ring-1 ring-border">
            {art}
          </div>
          <div className="min-w-0 flex-1">
            <TileText subject={subject} />
          </div>
        </div>
      </div>

      <div className="flex h-14 shrink-0 items-center justify-center gap-1 px-3 text-muted-foreground">
        {mode === 'design' && (
          <>
            <Button type="button" variant="ghost" size="sm" onClick={onShuffle}>
              <ShuffleIcon data-icon="inline-start" />
              {m['app.instances.icon.shuffle']()}
            </Button>
            <Button
              type="button"
              variant="ghost"
              size="sm"
              disabled={!onUndo}
              onClick={() => onUndo?.()}
            >
              <ArrowCounterClockwiseIcon data-icon="inline-start" />
              {m['app.action.undo']()}
            </Button>
          </>
        )}
      </div>
    </div>
  );
}

function DesignArt({ design }: { design: GeneratedIcon }) {
  return (
    <div
      className="absolute inset-0"
      style={backgroundStyle(design.background)}
    >
      <img
        key={design.symbol}
        src={symbolUrl(design.symbol)}
        alt=""
        className="size-full object-cover duration-200 ease-out animate-in fade-in-0 zoom-in-90 motion-reduce:animate-none"
      />
    </div>
  );
}
