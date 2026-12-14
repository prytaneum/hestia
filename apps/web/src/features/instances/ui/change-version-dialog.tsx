import { useState } from 'react';

import type { Instance } from '@/api/instance';
import { ErrorText } from '@/components/error-text';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { m } from '@/paraglide/messages.js';

import { instanceUpdate } from '../model/update';
import { useUpdateInstance } from '../queries/instances';
import { VersionList } from './version-list';

export function ChangeVersionDialog({
  instance,
  open,
  onOpenChange,
}: {
  instance: Instance;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="flex h-[36rem] max-h-[calc(100dvh-2rem)] flex-col sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{m['app.instances.change_version.title']()}</DialogTitle>
          <DialogDescription>
            {m['app.instances.change_version.description']()}
          </DialogDescription>
        </DialogHeader>
        <ChangeVersionForm
          instance={instance}
          onDone={() => onOpenChange(false)}
        />
      </DialogContent>
    </Dialog>
  );
}

function ChangeVersionForm({
  instance,
  onDone,
}: {
  instance: Instance;
  onDone: () => void;
}) {
  const update = useUpdateInstance(instance.id);
  const [version, setVersion] = useState(instance.gameVersion);

  return (
    <>
      <VersionList value={version} onChange={setVersion} />
      <ErrorText error={update.error} />
      <DialogFooter>
        <DialogClose render={<Button variant="outline" />}>
          {m['app.action.cancel']()}
        </DialogClose>
        <Button
          disabled={version === instance.gameVersion || update.isPending}
          onClick={() =>
            update.mutate(instanceUpdate(instance, { gameVersion: version }), {
              onSuccess: onDone,
            })
          }
        >
          {m['app.instances.change_version.submit']()}
        </Button>
      </DialogFooter>
    </>
  );
}
