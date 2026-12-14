import { cn } from 'cn';
import type { ReactNode } from 'react';

import type { View } from './view';

const layout: Record<View, string> = {
  grid: 'grid gap-3 [grid-template-columns:repeat(auto-fill,minmax(10rem,1fr))]',
  list: 'divide-y divide-border border border-border',
};

export function Collection({
  view,
  children,
}: {
  view: View;
  children: ReactNode;
}) {
  return <div className={cn(layout[view])}>{children}</div>;
}
