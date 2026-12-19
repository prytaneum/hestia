import { ArrowCircleUpIcon, TrashIcon, XIcon } from '@phosphor-icons/react';

import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

export function SelectionBar({
  count,
  busy,
  updates,
  onEnable,
  onDisable,
  onUpdate,
  onRemove,
  onClear,
}: {
  count: number;
  busy: boolean;
  updates: number;
  onEnable: () => void;
  onDisable: () => void;
  onUpdate: () => void;
  onRemove: () => void;
  onClear: () => void;
}) {
  return (
    <>
      <span className="text-xs font-medium tabular-nums" aria-live="polite">
        {m['app.content.selected_count']({ count: String(count) })}
      </span>
      {busy && <Spinner />}
      <ButtonGroup className="ml-2">
        <Button variant="outline" size="sm" disabled={busy} onClick={onEnable}>
          {m['app.content.enable']()}
        </Button>
        <Button variant="outline" size="sm" disabled={busy} onClick={onDisable}>
          {m['app.content.disable']()}
        </Button>
        {updates > 0 && (
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={onUpdate}
          >
            <ArrowCircleUpIcon data-icon="inline-start" />
            {m['app.content.update']()}
          </Button>
        )}
      </ButtonGroup>
      <Button
        variant="destructive"
        size="sm"
        disabled={busy}
        onClick={onRemove}
      >
        <TrashIcon data-icon="inline-start" />
        {m['app.content.remove']()}
      </Button>
      <Button
        variant="ghost"
        size="icon-sm"
        className="ml-auto"
        disabled={busy}
        aria-label={m['app.content.clear_selection']()}
        title={m['app.content.clear_selection']()}
        onClick={onClear}
      >
        <XIcon />
      </Button>
    </>
  );
}
