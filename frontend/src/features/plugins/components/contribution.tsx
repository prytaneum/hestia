import { PlugsIcon } from '@phosphor-icons/react';
import { Empty } from '@/components/empty';
import { m } from '@/paraglide/messages.js';
import { usePluginNamer } from '@/queries/plugin';
import { useContributions } from '../hooks';
import type { PageContribution } from '../registry';

// A plugin page has no module to mount yet, so the host draws only this placeholder.
export function PageBody({ page }: { page: PageContribution }) {
  const nameOf = usePluginNamer();
  if (page.component) return <page.component />;
  return (
    <Empty icon={PlugsIcon}>
      {m['plugin.page.pending']({ plugin: nameOf(page.plugin) })}
    </Empty>
  );
}

export function DetailSections({ plugin }: { plugin: string }) {
  const { pages } = useContributions();
  const sections = pages.filter(
    (page) => page.slot === 'detail' && page.plugin === plugin,
  );
  return sections.map((page) => (
    <section key={page.id} className="space-y-3">
      <h2 className="font-heading text-sm font-semibold">{page.title}</h2>
      <PageBody page={page} />
    </section>
  ));
}
