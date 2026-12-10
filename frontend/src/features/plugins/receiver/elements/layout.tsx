import { useId } from 'react';
import { Section as SectionBlock } from '@/components/layout/page';
import {
  TabsContent,
  TabsList,
  Tabs as TabsRoot,
  TabsTrigger,
} from '@/components/ui/tabs';
import { cn } from '@/lib/utils';
import type { Drawn } from './types';

const GAP = {
  none: 'gap-0',
  small: 'gap-2',
  medium: 'gap-4',
  large: 'gap-6',
} as const;

const ALIGN = {
  start: 'items-start',
  center: 'items-center',
  end: 'items-end',
  stretch: 'items-stretch',
} as const;

export function Page({ title, children, anchor }: Drawn<'Page'>) {
  const heading = useId();
  return (
    <section {...anchor} aria-labelledby={heading} className="space-y-4">
      <h2 id={heading} className="font-heading text-base font-semibold">
        {title}
      </h2>
      {children}
    </section>
  );
}

export function Stack({
  direction = 'vertical',
  gap = 'medium',
  align = 'stretch',
  children,
  anchor,
}: Drawn<'Stack'>) {
  return (
    <div
      {...anchor}
      className={cn(
        'flex',
        direction === 'vertical' ? 'flex-col' : 'flex-row flex-wrap',
        GAP[gap],
        ALIGN[align],
      )}
    >
      {children}
    </div>
  );
}

export function Grid({
  columns = 2,
  gap = 'medium',
  children,
  anchor,
}: Drawn<'Grid'>) {
  return (
    <div
      {...anchor}
      className={cn('grid', GAP[gap])}
      style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}
    >
      {children}
    </div>
  );
}

export function Section({ title, children, anchor }: Drawn<'Section'>) {
  return (
    <div {...anchor}>
      <SectionBlock title={title}>{children}</SectionBlock>
    </div>
  );
}

export function Tabs({
  label,
  tabs,
  value,
  onChange,
  children,
  anchor,
}: Drawn<'Tabs'>) {
  return (
    <TabsRoot
      {...anchor}
      value={value}
      onValueChange={(id) => onChange?.({ id: String(id) })}
    >
      <TabsList aria-label={label} variant="line">
        {tabs.map((tab) => (
          <TabsTrigger key={tab.id} value={tab.id}>
            {tab.label}
          </TabsTrigger>
        ))}
      </TabsList>
      <TabsContent value={value}>{children}</TabsContent>
    </TabsRoot>
  );
}
