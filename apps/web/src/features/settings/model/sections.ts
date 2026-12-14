export const SETTINGS_SECTIONS = [
  'general',
  'accounts',
  'storage',
  'java',
  'about',
] as const;

export type SettingsSectionId = (typeof SETTINGS_SECTIONS)[number];
