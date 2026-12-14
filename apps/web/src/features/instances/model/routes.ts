import { enumParam } from '@/lib/search-param';

const INSTANCE_TABS = ['overview', 'logs'] as const;

export type InstanceTab = (typeof INSTANCE_TABS)[number];

export const tabParam = enumParam(INSTANCE_TABS, 'overview');
