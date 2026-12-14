import { useSelector } from '@tanstack/react-form';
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
  numeric,
  mono,
  placeholder,
  disabled,
  autoFocus,
  className,
}: {
  id: string;
  label?: ReactNode;
  description?: ReactNode;
  numeric?: boolean;
  mono?: boolean;
  placeholder?: string;
  disabled?: boolean;
  autoFocus?: boolean;
  className?: string;
}) {
  const field = useFieldContext<string>();
  const submitted = useSelector(
    field.form.store,
    (state) => state.submissionAttempts > 0,
  );
  const invalid =
    (field.state.meta.isBlurred || submitted) && !field.state.meta.isValid;
  const errorId = `${id}-error`;

  return (
    <Field
      data-invalid={invalid}
      orientation={label ? 'vertical' : 'horizontal'}
      className={cn(!label && 'w-auto flex-col items-end')}
    >
      {label && <FieldLabel htmlFor={id}>{label}</FieldLabel>}
      <Input
        id={id}
        name={field.name}
        inputMode={numeric ? 'numeric' : undefined}
        className={cn('text-foreground', mono && 'font-mono', className)}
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
      {invalid && (
        <FieldError
          id={errorId}
          className={cn(!label && 'text-right')}
          errors={field.state.meta.errors}
        />
      )}
    </Field>
  );
}
