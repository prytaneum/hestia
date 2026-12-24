import { cn } from 'cn';
import type { ReactNode } from 'react';

import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';

const TRIGGER =
  'h-auto flex-none px-0 py-3 after:bg-ember group-data-horizontal/tabs:after:-bottom-px';

interface DetailTab<S> {
  id: string;
  label: () => string;
  useCount?: (subject: S) => number | undefined;
  fill?: boolean;
}

export function DetailTabs<S, T extends DetailTab<S>>({
  tabs,
  tab,
  fallback,
  onTabChange,
  subject,
  children,
}: {
  tabs: readonly T[];
  tab: string;
  fallback: string;
  onTabChange: (tab: string) => void;
  subject: S;
  children: (entry: T) => ReactNode;
}) {
  return (
    <Tabs
      value={tabs.some((entry) => entry.id === tab) ? tab : fallback}
      onValueChange={(value) => onTabChange(value as string)}
      className="min-h-0 flex-1 gap-0"
    >
      <TabsList
        variant="line"
        className="h-auto w-full justify-start gap-6 p-0"
      >
        {tabs.map((entry) => (
          <TabsTrigger key={entry.id} value={entry.id} className={TRIGGER}>
            {entry.label()}
            {entry.useCount && (
              <TabCount useCount={entry.useCount} subject={subject} />
            )}
          </TabsTrigger>
        ))}
      </TabsList>

      {tabs.map((entry) => (
        <TabsContent
          key={entry.id}
          value={entry.id}
          className={cn('flex flex-col pt-4', entry.fill && 'min-h-0')}
        >
          {children(entry)}
        </TabsContent>
      ))}
    </Tabs>
  );
}

function TabCount<S>({
  useCount,
  subject,
}: {
  useCount: (subject: S) => number | undefined;
  subject: S;
}) {
  const count = useCount(subject);
  if (!count) return null;
  return (
    <span className="bg-muted px-1.5 text-[10px] font-semibold text-muted-foreground tabular-nums">
      {count}
    </span>
  );
}
