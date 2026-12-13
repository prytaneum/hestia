import { ArrowClockwiseIcon, PlusIcon } from '@phosphor-icons/react';
import { cn } from 'cn';

import { Button } from '@/components/ui/button';
import {
  FieldDescription,
  FieldError,
  FieldLegend,
  FieldSet,
} from '@/components/ui/field';
import { Item, ItemActions, ItemGroup } from '@/components/ui/item';
import { Skeleton } from '@/components/ui/skeleton';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { useAddCustomJava, useDetectedJava } from './queries';
import { RuntimeContent } from './runtime-content';

export function DetectedSection() {
  const detected = useDetectedJava();
  const add = useAddCustomJava();
  const scanning = detected.isFetching;

  return (
    <FieldSet>
      <FieldLegend>{m['app.settings.java.detect_legend']()}</FieldLegend>
      <div className="flex items-center justify-between gap-4">
        <FieldDescription>
          {detected.data?.length === 0
            ? m['app.settings.java.detect_empty']()
            : m['app.settings.java.detect_description']()}
        </FieldDescription>
        <Button
          variant="ghost"
          size="sm"
          disabled={scanning}
          onClick={() => detected.refetch()}
        >
          <ArrowClockwiseIcon
            data-icon="inline-start"
            className={cn(scanning && 'animate-spin')}
          />
          {scanning
            ? m['app.settings.java.scanning']()
            : m['app.settings.java.scan']()}
        </Button>
      </div>
      {detected.isPending && <Skeleton className="h-14" />}
      {detected.data && detected.data.length > 0 && (
        <ItemGroup className="gap-2">
          {detected.data.map((runtime) => (
            <Item key={runtime.id} variant="outline" role="listitem">
              <RuntimeContent runtime={runtime} />
              <ItemActions>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={add.isPending}
                  onClick={() => add.mutate(runtime.executable)}
                >
                  <PlusIcon data-icon="inline-start" />
                  {m['app.settings.java.add']()}
                </Button>
              </ItemActions>
            </Item>
          ))}
        </ItemGroup>
      )}
      {detected.isError && (
        <FieldError>{errorMessage(detected.error)}</FieldError>
      )}
      {add.isError && <FieldError>{errorMessage(add.error)}</FieldError>}
    </FieldSet>
  );
}
