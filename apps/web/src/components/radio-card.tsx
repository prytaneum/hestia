import type { ReactNode } from 'react';

import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  FieldTitle,
} from '@/components/ui/field';
import { RadioGroupItem } from '@/components/ui/radio-group';

export function RadioCard({
  id,
  value,
  title,
  description,
}: {
  id: string;
  value: unknown;
  title: ReactNode;
  description?: ReactNode;
}) {
  return (
    <FieldLabel
      htmlFor={id}
      className="has-data-checked:border-ember/40 has-data-checked:bg-ember/10 dark:has-data-checked:border-ember/40 dark:has-data-checked:bg-ember/10"
    >
      <Field orientation="horizontal">
        <FieldContent>
          <FieldTitle>{title}</FieldTitle>
          {description && <FieldDescription>{description}</FieldDescription>}
        </FieldContent>
        <RadioGroupItem value={value} id={id} />
      </Field>
    </FieldLabel>
  );
}
