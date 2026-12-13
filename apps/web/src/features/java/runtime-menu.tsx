import {
  CopyIcon,
  DotsThreeVerticalIcon,
  TrashIcon,
} from '@phosphor-icons/react';

import type { Runtime } from '@/api/java';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

export function RuntimeMenu({
  runtime,
  busy,
  onRemove,
}: {
  runtime: Runtime;
  busy: boolean;
  onRemove: () => void;
}) {
  const label = m['app.settings.java.actions']();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            title={label}
          />
        }
      >
        <DotsThreeVerticalIcon weight="bold" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="min-w-44">
        <DropdownMenuItem
          onClick={() => navigator.clipboard.writeText(runtime.executable)}
        >
          <CopyIcon />
          {m['app.settings.java.copy_path']()}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem
          variant="destructive"
          disabled={busy}
          onClick={onRemove}
        >
          <TrashIcon />
          {runtime.source.kind === 'managed'
            ? m['app.settings.java.uninstall']()
            : m['app.settings.java.remove']()}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
