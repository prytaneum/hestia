import { useState } from 'react';

import type { GeneratedIcon, IconChoice, InstanceIcon } from '@/api/instance';
import { DropOverlay } from '@/components/drop-overlay';
import type { TileSubject } from '@/components/tile-preview';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useFileDrop } from '@/hooks/use-file-drop';
import { m } from '@/paraglide/messages.js';

import { randomIcon } from '../model/icon';
import { type IconCrop, newCrop } from '../model/icon-crop';
import { useOpenIconImage, useRenderIcon } from '../queries/icons';
import { IconDesignPanel } from './icon-editor-design';
import { IconImagePanel } from './icon-editor-image';
import { IconStage } from './icon-editor-stage';

type Mode = 'design' | 'image';

interface EditorProps {
  icon: InstanceIcon | IconChoice | null;
  image: string | null | undefined;
  subject: TileSubject;
  onSave: (icon: IconChoice | null) => void;
}

const TRIGGER =
  'h-full flex-none px-0 after:bg-ember group-data-horizontal/tabs:after:-bottom-px';

export function IconEditor({
  open,
  onOpenChange,
  ...props
}: EditorProps & { open: boolean; onOpenChange: (open: boolean) => void }) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="h-[min(640px,calc(100svh-4rem))] overflow-hidden p-0 sm:max-w-4xl">
        <EditorForm {...props} onClose={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function EditorForm({
  icon,
  image,
  subject,
  onSave,
  onClose,
}: EditorProps & { onClose: () => void }) {
  const [mode, setMode] = useState<Mode>(
    icon?.kind === 'image' ? 'image' : 'design',
  );
  const [history, setHistory] = useState<GeneratedIcon[]>(() => [
    icon?.kind === 'generated' ? icon : randomIcon(),
  ]);
  const [crop, setCrop] = useState<IconCrop | null>(
    icon?.kind === 'image' && image ? newCrop(image) : null,
  );
  const openImage = useOpenIconImage();
  const render = useRenderIcon();
  const design = history[history.length - 1];

  const openFile = (path: string) =>
    openImage.mutate(path, {
      onSuccess: (next) => {
        setCrop(next);
        setMode('image');
      },
    });
  const { ref, drag } = useFileDrop<HTMLDivElement>({
    onDrop: ([path]) => openFile(path),
    disabled: openImage.isPending,
  });
  const push = (next: GeneratedIcon) => {
    if (
      next.background !== design.background ||
      next.symbol !== design.symbol
    ) {
      setHistory([...history, next]);
    }
  };
  const finish = (next: IconChoice | null) => {
    onSave(next);
    onClose();
  };
  const save = () => {
    if (mode === 'design') finish(design);
    else if (crop) render.mutate(crop, { onSuccess: finish });
  };

  return (
    <div
      ref={ref}
      className="relative grid min-h-0 grid-cols-[20rem_minmax(0,1fr)]"
    >
      <IconStage
        mode={mode}
        design={design}
        crop={crop}
        subject={subject}
        onShuffle={() => push(randomIcon(design))}
        onUndo={
          history.length > 1 ? () => setHistory(history.slice(0, -1)) : null
        }
      />

      <div className="flex min-h-0 min-w-0 flex-col">
        <DialogTitle className="sr-only">
          {m['app.instances.icon.edit']()}
        </DialogTitle>
        <Tabs
          value={mode}
          onValueChange={(next) => setMode(next as Mode)}
          className="min-h-0 flex-1 gap-0"
        >
          <div className="border-b border-border px-5">
            <TabsList
              variant="line"
              className="gap-6 p-0 group-data-horizontal/tabs:h-11"
            >
              <TabsTrigger value="design" className={TRIGGER}>
                {m['app.instances.icon.tabs.design']()}
              </TabsTrigger>
              <TabsTrigger value="image" className={TRIGGER}>
                {m['app.instances.icon.tabs.image']()}
              </TabsTrigger>
            </TabsList>
          </div>
          <TabsContent value="design" className="min-h-0 overflow-y-auto p-5">
            <IconDesignPanel design={design} onChange={push} />
          </TabsContent>
          <TabsContent value="image" className="flex min-h-0 flex-col p-5">
            <IconImagePanel
              crop={crop}
              opening={openImage.isPending}
              onCrop={setCrop}
              onOpen={openFile}
            />
          </TabsContent>
        </Tabs>

        <div className="flex items-center gap-2 border-t border-border px-5 py-3">
          {icon && (
            <Button
              type="button"
              variant="ghost"
              className="-ml-2.5 text-muted-foreground"
              onClick={() => finish(null)}
            >
              {m['app.instances.icon.remove']()}
            </Button>
          )}
          <Button
            type="button"
            variant="outline"
            className="ml-auto"
            onClick={onClose}
          >
            {m['app.action.cancel']()}
          </Button>
          <Button
            type="button"
            variant="ember"
            disabled={render.isPending || (mode === 'image' && !crop)}
            onClick={save}
          >
            {m['app.instances.icon.save']()}
          </Button>
        </div>
      </div>

      <DropOverlay
        active={drag !== null}
        title={m['app.instances.icon.image.drop_active']()}
      />
    </div>
  );
}
