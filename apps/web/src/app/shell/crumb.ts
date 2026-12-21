import type { ComponentType } from 'react';

export type Crumb = ComponentType<{ params: Record<string, string> }>;

declare module '@tanstack/react-router' {
  interface StaticDataRouteOption {
    hidesActivityBar?: boolean;
    crumb?: Crumb;
  }
}
