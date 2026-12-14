import { ErrorText } from '@/components/error-text';
import { SaveButton, SaveStatus } from '@/components/save/save-button';
import type { SaveState } from '@/components/save/use-save-state';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { useFormContext } from './context';

export function SaveActions({
  state,
  error,
  disabled,
}: {
  state: SaveState;
  error?: unknown;
  disabled?: boolean;
}) {
  const form = useFormContext();

  return (
    <form.Subscribe selector={(formState) => formState.isDefaultValue}>
      {(pristine) => (
        <div className="flex items-center gap-2">
          <ErrorText error={error} className="min-w-0 flex-1" />
          <SaveStatus state={state} />
          <div className="ml-auto flex shrink-0 items-center gap-2">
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
        </div>
      )}
    </form.Subscribe>
  );
}
