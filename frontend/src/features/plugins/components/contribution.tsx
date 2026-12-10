import { useContributions } from '../hooks';
import type { EntryRef, PageContribution } from '../lib/registry';
import { PluginRoot } from './root';

export function PageBody({
  page,
  entry,
}: {
  page: PageContribution;
  entry?: EntryRef;
}) {
  return (
    <PluginRoot
      plugin={page.plugin}
      kind="page"
      id={page.id}
      entry={entry ?? null}
    />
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
