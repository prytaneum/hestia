import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

export function TabToolbar({ className, ...props }: ComponentProps<'div'>) {
  return (
    <div
      className={cn('mb-3 flex min-h-8 items-center gap-2', className)}
      {...props}
    />
  );
}
