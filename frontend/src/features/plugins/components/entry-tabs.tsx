import { TabsContent, TabsTrigger } from '@/components/ui/tabs';
import { useEntryPages } from '../hooks';
import { pluginTab } from '../lib';
import type { EntryRef } from '../lib/registry';
import { PageBody } from './contribution';
import { PluginOrigin } from './mark';
import { PluginOff } from './off';

export function PluginTabTriggers({ entry }: { entry: EntryRef }) {
  return useEntryPages(entry).map(({ page }) => (
    <TabsTrigger
      key={pluginTab(page.plugin, page.id)}
      value={pluginTab(page.plugin, page.id)}
    >
      {page.title}
    </TabsTrigger>
  ));
}

export function PluginTabPanels({ entry }: { entry: EntryRef }) {
  return useEntryPages(entry).map(({ page, off }) => (
    <TabsContent
      key={pluginTab(page.plugin, page.id)}
      value={pluginTab(page.plugin, page.id)}
      className="space-y-4 p-5"
    >
      {off ? (
        <PluginOff plugin={page.plugin} />
      ) : (
        <>
          <PluginOrigin plugin={page.plugin} />
          <PageBody page={page} entry={entry} />
        </>
      )}
    </TabsContent>
  ));
}
