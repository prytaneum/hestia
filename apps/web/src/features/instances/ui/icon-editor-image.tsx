import {
  ImageIcon,
  MagnifyingGlassMinusIcon,
  MagnifyingGlassPlusIcon,
} from '@phosphor-icons/react';

import { dialogApi } from '@/api/native/dialog';
import { EmptyState } from '@/components/empty-state';
import { Button } from '@/components/ui/button';
import { Slider } from '@/components/ui/slider';
import { m } from '@/paraglide/messages.js';

import { type IconCrop, MAX_ZOOM, zoomCrop } from '../model/icon-crop';
import { IconCropper } from './icon-editor-cropper';

const IMAGE_EXTENSIONS = ['png', 'jpg', 'jpeg', 'webp', 'gif'];

export function IconImagePanel({
  crop,
  opening,
  onCrop,
  onOpen,
}: {
  crop: IconCrop | null;
  opening: boolean;
  onCrop: (crop: IconCrop) => void;
  onOpen: (path: string) => void;
}) {
  const pick = async () => {
    const path = await dialogApi.pickFile(
      m['app.instances.icon.image.picker_title'](),
      [
        {
          name: m['app.instances.icon.image.filter'](),
          extensions: IMAGE_EXTENSIONS,
        },
      ],
    );
    if (path) onOpen(path);
  };

  if (!crop) {
    return (
      <EmptyState
        className="min-h-0 flex-1 border border-dashed border-border"
        icon={<ImageIcon />}
        title={m['app.instances.icon.image.drop']()}
        description={m['app.instances.icon.image.formats']()}
        action={
          <Button type="button" size="sm" disabled={opening} onClick={pick}>
            {m['app.instances.icon.image.choose']()}
          </Button>
        }
      />
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-4">
      <IconCropper crop={crop} onCrop={onCrop} />
      <div className="flex items-center gap-3 text-muted-foreground">
        <MagnifyingGlassMinusIcon className="size-4 shrink-0" />
        <Slider
          aria-label={m['app.instances.icon.image.zoom']()}
          min={1}
          max={MAX_ZOOM}
          step={0.05}
          value={[crop.zoom]}
          onValueChange={(value) =>
            onCrop(zoomCrop(crop, Array.isArray(value) ? value[0] : value))
          }
        />
        <MagnifyingGlassPlusIcon className="size-4 shrink-0" />
        <Button
          type="button"
          variant="outline"
          size="sm"
          className="ml-3 text-foreground"
          disabled={opening}
          onClick={pick}
        >
          {m['app.instances.icon.image.replace']()}
        </Button>
      </div>
    </div>
  );
}
