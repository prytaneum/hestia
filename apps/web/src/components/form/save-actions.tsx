import { SaveButton, SaveStatus } from '@/components/save/save-button';
import type { SaveState } from '@/components/save/use-save-state';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { useFormContext } from './context';

export function SaveActions({
  state,
  disabled,
}: {
  state: SaveState;
  disabled?: boolean;
}) {
  const form = useFormContext();

  return (
    <form.Subscribe selector={(formState) => formState.isDefaultValue}>
      {(pristine) => (
        <div className="flex items-center justify-end gap-2">
          <SaveStatus state={state} />
          {!pristine && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              disabled={disabled || state === 'saving'}
              onClick={() => form.reset()}
            >
              {m['app.action.discard']()}
            </Button>
          )}
          <SaveButton
            type="submit"
            state={state}
            disabled={disabled || (pristine && state === 'idle')}
          />
        </div>
      )}
    </form.Subscribe>
  );
}
