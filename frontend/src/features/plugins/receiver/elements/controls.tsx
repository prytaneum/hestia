import { useContext, useId, useState } from 'react';
import { SwitchRow } from '@/components/controls/setting-controls';
import { Button as ButtonControl } from '@/components/ui/button';
import { Checkbox as CheckboxControl } from '@/components/ui/checkbox';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input as InputControl } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import {
  SelectContent,
  Select as SelectControl,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Slider as SliderControl } from '@/components/ui/slider';
import { m } from '@/paraglide/messages.js';
import { iconNamed } from '../../lib/icons';
import { type Drawn, Source } from './types';

const VARIANT = {
  primary: 'default',
  secondary: 'secondary',
  danger: 'destructive',
} as const;

function useDraft<T>(value: T) {
  const [state, setState] = useState({
    draft: value,
    seen: value,
    sent: [] as T[],
  });
  let current = state;
  if (state.seen !== value) {
    const echoed = state.sent.indexOf(value);
    current =
      echoed >= 0
        ? { ...state, seen: value, sent: state.sent.slice(echoed + 1) }
        : { draft: value, seen: value, sent: [] };
    setState(current);
  }
  const send = (next: T) =>
    setState((now) => ({
      ...now,
      draft: next,
      sent: [...now.sent, next],
    }));
  return [current.draft, send] as const;
}

export function Input({
  label,
  value,
  type = 'text',
  placeholder,
  disabled,
  onInput,
  anchor,
}: Drawn<'Input'>) {
  const id = useId();
  const [draft, setDraft] = useDraft(value);
  return (
    <div {...anchor} className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      <InputControl
        id={id}
        type={type}
        value={draft}
        placeholder={placeholder}
        disabled={disabled}
        onChange={(event) => {
          setDraft(event.target.value);
          onInput?.({ value: event.target.value });
        }}
      />
    </div>
  );
}

export function Select({
  label,
  value,
  options,
  disabled,
  onChange,
  anchor,
}: Drawn<'Select'>) {
  const id = useId();
  const [draft, setDraft] = useDraft(value);
  return (
    <div {...anchor} className="space-y-1.5">
      <Label id={id}>{label}</Label>
      <SelectControl
        items={options}
        value={draft}
        disabled={disabled}
        onValueChange={(next) => {
          setDraft(String(next));
          onChange?.({ value: String(next) });
        }}
      >
        <SelectTrigger aria-labelledby={id} className="w-full">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {options.map((option) => (
            <SelectItem key={option.value} value={option.value}>
              {option.label}
            </SelectItem>
          ))}
        </SelectContent>
      </SelectControl>
    </div>
  );
}

export function Switch({
  label,
  checked,
  disabled,
  onChange,
  anchor,
}: Drawn<'Switch'>) {
  const id = useId();
  return (
    <div {...anchor}>
      <SwitchRow
        id={id}
        label={label}
        checked={checked}
        disabled={disabled}
        onChange={(next) => onChange?.({ checked: next })}
      />
    </div>
  );
}

export function Checkbox({
  label,
  checked,
  disabled,
  onChange,
  anchor,
}: Drawn<'Checkbox'>) {
  const id = useId();
  return (
    <div {...anchor}>
      <Field orientation="horizontal">
        <CheckboxControl
          id={id}
          checked={checked}
          disabled={disabled}
          onCheckedChange={(next) => onChange?.({ checked: next === true })}
        />
        <FieldLabel htmlFor={id} className="font-normal">
          {label}
        </FieldLabel>
      </Field>
    </div>
  );
}

export function Slider({
  label,
  value,
  min,
  max,
  step,
  disabled,
  onChange,
  anchor,
}: Drawn<'Slider'>) {
  const id = useId();
  const [draft, setDraft] = useDraft(value);
  return (
    <div {...anchor} className="space-y-2">
      <Label id={id}>{label}</Label>
      <SliderControl
        aria-labelledby={id}
        value={draft}
        min={min}
        max={max}
        step={step}
        disabled={disabled}
        onValueChange={(next) => {
          const picked = Array.isArray(next) ? next[0] : next;
          setDraft(picked);
          onChange?.({ value: picked });
        }}
      />
    </div>
  );
}

export function Button({
  label,
  icon,
  iconOnly,
  variant = 'primary',
  disabled,
  confirm,
  onPress,
  anchor,
}: Drawn<'Button'>) {
  const source = useContext(Source);
  const [asking, setAsking] = useState(false);
  const Glyph = iconNamed(icon);
  const bare = Boolean(iconOnly && Glyph);
  return (
    <>
      <ButtonControl
        {...anchor}
        variant={VARIANT[variant]}
        size={bare ? 'icon' : 'default'}
        aria-label={bare ? label : undefined}
        data-icon={Glyph && !bare ? 'inline-start' : undefined}
        disabled={disabled}
        onClick={() => (confirm ? setAsking(true) : onPress?.({}))}
      >
        {Glyph && <Glyph weight="bold" aria-hidden />}
        {!bare && label}
      </ButtonControl>
      {confirm && (
        <ConfirmDialog
          open={asking}
          onOpenChange={setAsking}
          title={confirm.title}
          description={
            <>
              {confirm.message}
              <span className="mt-1 block">
                {m['plugin.ui.from']({ plugin: source })}
              </span>
            </>
          }
          destructive={variant === 'danger'}
          onConfirm={() => onPress?.({})}
        />
      )}
    </>
  );
}
