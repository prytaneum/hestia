import type { ReactNode } from 'react';

import type { Runtime } from '@/api/java';
import {
  ItemContent,
  ItemDescription,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';

import { runtimeDetails } from './labels';
import { sourceIcon } from './source-icon';

export function RuntimeContent({
  runtime,
  badge,
}: {
  runtime: Runtime;
  badge?: ReactNode;
}) {
  const Icon = sourceIcon[runtime.source.kind];

  return (
    <>
      <ItemMedia variant="icon">
        <Icon />
      </ItemMedia>
      <ItemContent className="min-w-0 gap-0.5">
        <ItemTitle>
          {runtime.vendor}
          <span className="font-mono font-normal text-muted-foreground">
            {runtime.version}
          </span>
          {badge}
        </ItemTitle>
        <ItemDescription>{runtimeDetails(runtime)}</ItemDescription>
        {runtime.source.kind !== 'managed' && (
          <ItemDescription
            className="truncate font-mono"
            title={runtime.executable}
          >
            {runtime.executable}
          </ItemDescription>
        )}
      </ItemContent>
    </>
  );
}
