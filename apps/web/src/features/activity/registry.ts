import type { ProgressUnit } from '@/lib/format';
import { type Contribution, createRegistry } from '@/lib/registry';

export interface ActivityItem {
  id: string;
  title: string;
  detail?: string;
  done: number;
  total: number;
  unit?: ProgressUnit;
  open?: () => void;
}

export interface ActivitySource extends Contribution {
  useItems: () => ActivityItem[];
}

export const activitySources = createRegistry<ActivitySource>();
