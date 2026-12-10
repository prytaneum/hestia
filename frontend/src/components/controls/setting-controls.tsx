import { type ReactNode, useState } from 'react';

import { SaveButton, SaveStatus } from '@/components/controls/save-button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Switch } from '@/components/ui/switch';
import { useSaveState } from '@/hooks/use-save-state';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';

export function SettingGroup({
  legend,
  description,
  children,
}: {
  legend: ReactNode;
  description?: ReactNode;
  children: ReactNode;
}) {
  return (
    <FieldSet>
      <FieldLegend>{legend}</FieldLegend>
      <FieldGroup>
        {description && <FieldDescription>{description}</FieldDescription>}
        {children}
      </FieldGroup>
    </FieldSet>
  );
}

export function SettingList({ children }: { children: ReactNode }) {
  return (
    <div className="divide-y divide-border border border-border">
      {children}
    </div>
  );
}

export function SettingRow({
  htmlFor,
  label,
  description,
  children,
}: {
  htmlFor?: string;
  label: ReactNode;
  description?: ReactNode;
  children: ReactNode;
}) {
  const Title = htmlFor ? 'label' : 'div';
  return (
    <div className="flex min-h-11 items-center gap-4 px-3 py-2">
      <div className="min-w-0 flex-1">
        <Title htmlFor={htmlFor} className="flex items-center gap-2 text-xs">
          {label}
        </Title>
        {description && (
          <div className="text-[11px] text-muted-foreground">{description}</div>
        )}
      </div>
      <div className="flex shrink-0 items-center gap-2">{children}</div>
    </div>
  );
}

export function SwitchRow({
  id,
  label,
  description,
  checked,
  disabled,
  onChange,
}: {
  id: string;
  label: ReactNode;
  description?: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <Field orientation="horizontal">
      <FieldContent>
        <FieldLabel htmlFor={id} className="font-normal">
          {label}
        </FieldLabel>
        {description && <FieldDescription>{description}</FieldDescription>}
      </FieldContent>
      <Switch
        id={id}
        checked={checked}
        disabled={disabled}
        onCheckedChange={(next) => onChange(next === true)}
      />
    </Field>
  );
}

export function SavedInput({
  id,
  value,
  onSave,
  type,
  mono,
  placeholder,
  disabled,
  trailing,
  confirm,
  min,
  max,
  invalid,
}: {
  id: string;
  value: string;
  onSave: (value: string) => Promise<unknown>;
  type?: 'password' | 'number';
  mono?: boolean;
  placeholder?: string;
  disabled?: boolean;
  trailing?: boolean;
  confirm?: { title: string; description: string };
  min?: number;
  max?: number;
  invalid?: (text: string) => string | undefined;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const [seenValue, setSeenValue] = useState(value);
  const { state, run } = useSaveState();
  const current = draft ?? value;
  const problem = invalid?.(current.trim());
  const dirty = current.trim() !== value && !problem;

  if (value !== seenValue) {
    setSeenValue(value);
    setDraft(null);
  }

  const save = () => {
    if (dirty) void run(() => onSave(current.trim()));
  };

  return (
    <div
      className={cn(
        'flex items-center gap-2',
        trailing ? 'flex-row-reverse' : 'max-w-md',
      )}
    >
      <Input
        id={id}
        type={type}
        autoComplete={type === 'password' ? 'off' : undefined}
        className={cn(
          trailing ? (type === 'number' ? 'w-24' : 'w-64') : 'flex-1',
          mono && 'font-mono',
        )}
        placeholder={placeholder}
        min={min}
        max={max}
        aria-invalid={problem ? true : undefined}
        value={current}
        disabled={disabled}
        onChange={(e) => setDraft(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter' && dirty && !confirm) save();
        }}
      />
      {problem && (
        <span role="alert" className="text-[11px] text-destructive">
          {problem}
        </span>
      )}
      <SaveStatus state={state} />
      {(dirty || state !== 'idle') &&
        (confirm ? (
          <ConfirmDialog
            trigger={<SaveButton variant="outline" state={state} />}
            title={confirm.title}
            description={confirm.description}
            confirmLabel={m['app.action.save']()}
            onConfirm={save}
          />
        ) : (
          <SaveButton variant="outline" state={state} onClick={save} />
        ))}
    </div>
  );
}
