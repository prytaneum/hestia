import { CheckIcon } from '@phosphor-icons/react';

import {
  Field,
  FieldContent,
  FieldLabel,
  FieldTitle,
} from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';

import { majorLabel } from './labels';

export const MAJORS = [25, 21, 17, 8];

export function MajorPicker({
  value,
  installed,
  onChange,
}: {
  value: number;
  installed: Set<number>;
  onChange: (major: number) => void;
}) {
  return (
    <RadioGroup
      value={value}
      onValueChange={(next) => onChange(next as number)}
      className="grid-cols-2 sm:grid-cols-4"
    >
      {MAJORS.map((major) => (
        <FieldLabel key={major} htmlFor={`java-major-${major}`}>
          <Field orientation="horizontal">
            <FieldContent>
              <FieldTitle>
                {majorLabel(major)}
                {installed.has(major) && (
                  <CheckIcon className="size-3 text-muted-foreground" />
                )}
              </FieldTitle>
            </FieldContent>
            <RadioGroupItem value={major} id={`java-major-${major}`} />
          </Field>
        </FieldLabel>
      ))}
    </RadioGroup>
  );
}
