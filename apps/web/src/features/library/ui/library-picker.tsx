import { CaretUpDownIcon, CubeIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';

import type { Instance } from '@/api/instance';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { InstanceIcon, useLoaderName } from '@/features/instances';
import { m } from '@/paraglide/messages.js';

import { useLibraryState } from '../store';

const RECENT_INSTANCES = 6;

export function InstancePicker({
  instance,
  instances,
}: {
  instance: Instance;
  instances: Instance[];
}) {
  const { select } = useLibraryState();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="outline"
            className="h-12 w-full max-w-72 justify-start gap-2.5 px-1.5 text-left"
            aria-label={m['app.library.choose_instance']()}
          />
        }
      >
        <InstanceIcon instance={instance} />
        <InstanceLabel instance={instance} />
        <CaretUpDownIcon className="mr-1 ml-auto text-muted-foreground" />
      </DropdownMenuTrigger>
      <DropdownMenuContent
        side="top"
        align="start"
        className="w-(--anchor-width)"
      >
        <DropdownMenuRadioGroup value={instance.id} onValueChange={select}>
          {instances.slice(0, RECENT_INSTANCES).map((item) => (
            <DropdownMenuRadioItem key={item.id} value={item.id}>
              <InstanceIcon instance={item} />
              <InstanceLabel instance={item} />
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuItem render={<Link to="/instances" />}>
          <CubeIcon />
          {m['app.library.all_instances']()}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function InstanceLabel({ instance }: { instance: Instance }) {
  const loader = useLoaderName(instance.loader);
  return (
    <span className="grid min-w-0 leading-snug">
      <span className="truncate font-semibold">{instance.name}</span>
      <span className="truncate text-[11px] font-normal text-muted-foreground">
        {loader} {instance.gameVersion}
      </span>
    </span>
  );
}
