import { FolderOpenIcon } from '@phosphor-icons/react';
import { useMutation } from '@tanstack/react-query';
import { useState } from 'react';
import { dialog, type Inspection } from '@/api';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { pluginMutations } from '@/queries/plugin';
import { PluginFault } from '../components';
import { GrantReview } from './review';

export function InstallFromDirectory() {
  const inspect = useMutation({
    ...pluginMutations.inspectDirectory(),
    meta: { notify: false },
  });
  const install = useMutation({
    ...pluginMutations.installDirectory(),
    meta: { notify: false },
  });
  const [reviewing, setReviewing] = useState<{
    path: string;
    inspection: Inspection;
  }>();

  const choose = async () => {
    const path = await dialog.pickFolder();
    if (!path) return;
    inspect.mutate(path, {
      onSuccess: (inspection) => setReviewing({ path, inspection }),
    });
  };

  const close = () => {
    setReviewing(undefined);
    install.reset();
  };

  return (
    <>
      <PluginFault error={inspect.error} />
      <Button
        variant="outline"
        size="sm"
        disabled={inspect.isPending}
        onClick={() => void choose()}
      >
        {inspect.isPending ? <Spinner /> : <FolderOpenIcon aria-hidden />}
        {m['plugin.manager.install.directory.action']()}
      </Button>
      {reviewing && (
        <GrantReview
          inspection={reviewing.inspection}
          pending={install.isPending}
          error={install.error}
          onClose={close}
          onInstall={(choice) =>
            install.mutate(
              {
                path: reviewing.path,
                approvalDigest: reviewing.inspection.approvalDigest,
                choice,
              },
              { onSuccess: close },
            )
          }
        />
      )}
    </>
  );
}
