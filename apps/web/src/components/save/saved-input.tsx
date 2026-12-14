import { cn } from 'cn';
import { useState } from 'react';

import { FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { errorMessage } from '@/lib/errors';

import { SaveButton, SaveStatus } from './save-button';
import { useSaveState } from './use-save-state';

export function SavedInput({
  id,
  value,
  onSave,
  validate,
  type,
  mono,
  placeholder,
  disabled,
  trailing,
  className,
}: {
  id: string;
  value: string;
  onSave: (value: string) => Promise<unknown>;
  validate?: (value: string) => string | null;
  type?: 'number';
  mono?: boolean;
  placeholder?: string;
  disabled?: boolean;
  trailing?: boolean;
  className?: string;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const [seenValue, setSeenValue] = useState(value);
  const [error, setError] = useState<string | null>(null);
  const { state, run } = useSaveState();
  const current = draft ?? value;
  const dirty = current.trim() !== value;
  const errorId = `${id}-error`;

  if (value !== seenValue) {
    setSeenValue(value);
    setDraft(null);
    setError(null);
  }

  const save = async () => {
    if (!dirty) return;
    const next = current.trim();
    const invalid = validate?.(next) ?? null;
    setError(invalid);
    if (invalid) return;
    const failure = await run(() => onSave(next));
    if (failure !== null) setError(errorMessage(failure));
  };

  const reset = () => {
    setDraft(null);
    setError(null);
  };

  return (
    <div
      className={cn('flex flex-col gap-1', trailing ? 'items-end' : 'max-w-md')}
    >
      <div
        className={cn(
          'flex w-full items-center gap-2',
          trailing && 'flex-row-reverse',
        )}
      >
        <Input
          id={id}
          type={type}
          inputMode={type === 'number' ? 'numeric' : undefined}
          className={cn(
            trailing ? (type === 'number' ? 'w-24' : 'w-64') : 'flex-1',
            mono && 'font-mono',
            className,
          )}
          placeholder={placeholder}
          value={current}
          disabled={disabled}
          aria-invalid={error !== null}
          aria-describedby={error !== null ? errorId : undefined}
          onChange={(event) => {
            setDraft(event.target.value);
            setError(null);
          }}
          onKeyDown={(event) => {
            if (event.key === 'Enter') void save();
            if (event.key === 'Escape') reset();
          }}
        />
        <SaveStatus state={state} />
        {(dirty || state !== 'idle') && (
          <SaveButton
            variant="outline"
            state={state}
            disabled={disabled}
            onClick={() => void save()}
          />
        )}
      </div>
      {error !== null && <FieldError id={errorId}>{error}</FieldError>}
    </div>
  );
}
