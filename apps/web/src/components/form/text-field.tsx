import { cn } from 'cn';
import type { ReactNode } from 'react';

import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';

import { useFieldContext } from './context';

export function TextField({
  id,
  label,
  description,
  type,
  mono,
  placeholder,
  disabled,
  autoFocus,
  className,
}: {
  id: string;
  label?: ReactNode;
  description?: ReactNode;
  type?: 'number';
  mono?: boolean;
  placeholder?: string;
  disabled?: boolean;
  autoFocus?: boolean;
  className?: string;
}) {
  const field = useFieldContext<string>();
  const invalid = field.state.meta.isTouched && !field.state.meta.isValid;
  const errorId = `${id}-error`;

  return (
    <Field data-invalid={invalid} className={className}>
      {label && <FieldLabel htmlFor={id}>{label}</FieldLabel>}
      <Input
        id={id}
        name={field.name}
        type={type}
        inputMode={type === 'number' ? 'numeric' : undefined}
        className={cn(mono && 'font-mono')}
        placeholder={placeholder}
        disabled={disabled}
        autoFocus={autoFocus}
        value={field.state.value}
        aria-invalid={invalid}
        aria-describedby={invalid ? errorId : undefined}
        onBlur={field.handleBlur}
        onChange={(event) => field.handleChange(event.target.value)}
      />
      {description && <FieldDescription>{description}</FieldDescription>}
      {invalid && <FieldError id={errorId} errors={field.state.meta.errors} />}
    </Field>
  );
}
