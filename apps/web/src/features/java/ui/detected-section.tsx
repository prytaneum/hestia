import { ArrowClockwiseIcon, PlusIcon } from '@phosphor-icons/react';
import { cn } from 'cn';

import { ErrorText } from '@/components/error-text';
import { QueryState } from '@/components/query-state';
import { SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { Item, ItemActions } from '@/components/ui/item';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import { useAddCustomJava, useDetectedJava } from '../queries/runtimes';
import { RuntimeContent } from './runtime-content';

export function DetectedSection() {
  const detected = useDetectedJava();
  const add = useAddCustomJava();
  const scanning = detected.isFetching;

  return (
    <SettingsSection
      title={m['app.settings.java.detect_legend']()}
      description={
        detected.data?.length === 0
          ? m['app.settings.java.detect_empty']()
          : m['app.settings.java.detect_description']()
      }
      actions={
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
      }
    >
      <QueryState
        query={detected}
        pending={<Skeleton className="h-14" />}
        empty={null}
      >
        {(runtimes) => (
          <SettingList>
            {runtimes.map((runtime) => (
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
          </SettingList>
        )}
      </QueryState>
      <ErrorText error={add.error} />
    </SettingsSection>
  );
}
