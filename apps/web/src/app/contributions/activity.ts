import { activitySources } from '@/features/activity';
import { useContentActivity } from '@/features/content';
import { useInstanceActivity } from '@/features/instances';
import { useJavaActivity } from '@/features/java';
import { useServerActivity } from '@/features/servers';
import { useSettingsDialog } from '@/features/settings';

function useJavaItems() {
  const settings = useSettingsDialog();
  return useJavaActivity().map((item) => ({
    ...item,
    open: () => settings.open('java'),
  }));
}

export function registerActivity() {
  activitySources.register(
    { id: 'instances', order: 10, useItems: useInstanceActivity },
    { id: 'servers', order: 15, useItems: useServerActivity },
    { id: 'content', order: 20, useItems: useContentActivity },
    { id: 'java', order: 30, useItems: useJavaItems },
  );
}
