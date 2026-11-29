import type { ReactNode } from 'react';
import { useFormContext } from '@/components/form/context';
import { Button } from '@/components/ui/button';

export function SubmitButton({
  children,
  className,
  disabled,
}: {
  children: ReactNode;
  className?: string;
  disabled?: boolean;
}) {
  const form = useFormContext();
  return (
    <form.Subscribe selector={(state) => state.isSubmitting}>
      {(isSubmitting) => (
        <Button
          type="submit"
          className={className}
          disabled={disabled || isSubmitting}
        >
          {children}
        </Button>
      )}
    </form.Subscribe>
  );
}
