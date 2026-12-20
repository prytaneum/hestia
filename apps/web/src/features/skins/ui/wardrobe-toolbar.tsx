import type { ReactNode } from 'react';

import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';

export function WardrobeToolbar({
  tabs,
  tab,
  onTab,
  children,
}: {
  tabs: { id: string; label: string }[];
  tab: string;
  onTab: (tab: string) => void;
  children: ReactNode;
}) {
  return (
    <div className="relative flex items-center justify-between px-6 pt-4">
      <Tabs value={tab} onValueChange={(next) => onTab(next as string)}>
        <TabsList variant="line" className="h-auto gap-6 p-0">
          {tabs.map(({ id, label }) => (
            <TabsTrigger
              key={id}
              value={id}
              className="h-auto flex-none px-0 py-2 after:bg-ember group-data-horizontal/tabs:after:bottom-0"
            >
              {label}
            </TabsTrigger>
          ))}
        </TabsList>
      </Tabs>
      {children}
    </div>
  );
}
