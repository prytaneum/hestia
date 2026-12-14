import { cn } from 'cn';

import { FieldError } from '@/components/ui/field';
import { errorMessage } from '@/lib/errors';

export function ErrorText({
  error,
  className,
}: {
  error: unknown;
  className?: string;
}) {
  if (error == null) return null;
  return (
    <FieldError className={cn('wrap-break-word', className)}>
      {errorMessage(error)}
    </FieldError>
  );
}
