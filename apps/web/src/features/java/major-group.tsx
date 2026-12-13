import type { ReactNode } from 'react';

import { ItemGroup } from '@/components/ui/item';

import { majorLabel } from './labels';

export function MajorGroup({
  major,
  children,
}: {
  major: number;
  children: ReactNode;
}) {
  const id = `java-major-${major}`;

  return (
    <section aria-labelledby={id} className="flex flex-col gap-2">
      <h3 id={id} className="font-medium text-muted-foreground text-xs">
        {majorLabel(major)}
      </h3>
      <ItemGroup className="gap-2">{children}</ItemGroup>
    </section>
  );
}
