export { tabParam } from './model/routes';
export { useInstanceActivity } from './queries/activity';
export { useInstanceEvents } from './queries/events';
export { useInstances } from './queries/instances';
export {
  type InstanceSettingsEntry,
  type InstanceTabEntry,
  type InstanceTabProps,
  instanceSettingsSections,
  instanceTabs,
  type SettingsSectionProps,
} from './registry';
export { InstanceCrumb } from './ui/detail-crumb';
export { LogsTab } from './ui/detail-logs';
export { OverviewTab } from './ui/detail-overview';
export { InstanceDetailPage } from './ui/detail-page';
export { InstancesPage } from './ui/list-page';
export { GeneralSettings } from './ui/settings-general';
export { JavaSettings } from './ui/settings-java';
export { SyncSettings } from './ui/settings-sync';
export { SyncSection } from './ui/sync-section';
