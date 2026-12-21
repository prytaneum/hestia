import { PlusIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';

import type { Instance } from '@/api/instance';
import { Button } from '@/components/ui/button';
import {
  LaunchControl,
  SettingsButton,
  useInstanceStatuses,
} from '@/features/instances';
import { m } from '@/paraglide/messages.js';

import { InstancePicker } from './library-picker';
import { LibraryStack } from './library-stack';

export function LibraryDock({
  instance,
  instances,
}: {
  instance: Instance | undefined;
  instances: Instance[];
}) {
  const statuses = useInstanceStatuses();

  return (
    <div className="relative grid h-18 shrink-0 grid-cols-[1fr_auto_1fr] items-center gap-4 border-y border-border bg-card px-4">
      {instance ? (
        <>
          <InstancePicker instance={instance} instances={instances} />
          <div className="relative">
            <LaunchControl
              instance={instance}
              status={statuses[instance.id]}
              size="hero"
            />
            <LibraryStack
              key={instance.id}
              instance={instance}
              status={statuses[instance.id]}
            />
          </div>
          <div className="justify-self-end">
            <SettingsButton instanceId={instance.id} />
          </div>
        </>
      ) : (
        <Button
          variant="ember"
          className="col-start-2 h-11 px-5 text-sm"
          render={<Link to="/instances" />}
          nativeButton={false}
        >
          <PlusIcon data-icon="inline-start" weight="bold" />
          {m['app.library.create_first']()}
        </Button>
      )}
    </div>
  );
}
