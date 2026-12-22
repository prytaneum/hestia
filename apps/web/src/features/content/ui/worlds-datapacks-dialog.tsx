import type { Instance } from '@/api/instance';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { m } from '@/paraglide/messages.js';

import { instanceHost } from '../model/host';
import { ContentList } from './installed-list';

export function DatapacksDialog({
  instance,
  world,
  onClose,
}: {
  instance: Instance;
  world: string | null;
  onClose: () => void;
}) {
  return (
    <Dialog open={world !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex h-[36rem] max-h-[calc(100dvh-2rem)] flex-col sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>
            {m['app.content.worlds.datapacks_title']({ world: world ?? '' })}
          </DialogTitle>
          <DialogDescription>
            {m['app.content.worlds.datapacks_description']()}
          </DialogDescription>
        </DialogHeader>
        {world !== null && (
          <ContentList
            host={instanceHost(instance)}
            folders={[{ kind: 'data_pack', world }]}
          />
        )}
      </DialogContent>
    </Dialog>
  );
}
