import { TabsContent, TabsTrigger } from '@/components/ui/tabs';
import { useContributions } from '../hooks';
import { pluginTab } from '../lib';
import type { EntryRef } from '../registry';
import { PageBody } from './contribution';
import { PluginOrigin } from './mark';

export function PluginTabTriggers({ entry }: { entry: EntryRef }) {
  const { pages } = useContributions(entry);
  return pages
    .filter((page) => page.slot === 'entry')
    .map((page) => (
      <TabsTrigger
        key={pluginTab(page.plugin, page.id)}
        value={pluginTab(page.plugin, page.id)}
      >
        {page.title}
      </TabsTrigger>
    ));
}

export function PluginTabPanels({ entry }: { entry: EntryRef }) {
  const { pages } = useContributions(entry);
  return pages
    .filter((page) => page.slot === 'entry')
    .map((page) => (
      <TabsContent
        key={pluginTab(page.plugin, page.id)}
        value={pluginTab(page.plugin, page.id)}
        className="space-y-4 p-5"
      >
        <PluginOrigin plugin={page.plugin} />
        <PageBody page={page} entry={entry} />
      </TabsContent>
    ));
}
