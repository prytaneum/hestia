import type { Instance } from '@/api/instance';

export const INSTANCE_SETTINGS_SECTIONS = ['general', 'java'] as const;

export type InstanceSettingsSection =
  (typeof INSTANCE_SETTINGS_SECTIONS)[number];

export interface SettingsSectionProps {
  instance: Instance;
  busy: boolean;
  onDirtyChange: (dirty: boolean) => void;
}
