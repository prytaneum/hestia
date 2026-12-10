import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { chipClass } from '@/components/display/chip';
import { m } from '@/paraglide/messages.js';
import { pluginQueries } from '@/queries/plugin';

const SECTIONS = [
  { to: '/plugins', label: m['plugin.manager.tabs.installed'], exact: true },
  { to: '/plugins/catalogue', label: m['plugin.manager.tabs.catalogue'] },
  { to: '/plugins/updates', label: m['plugin.manager.tabs.updates'] },
  { to: '/plugins/repositories', label: m['plugin.manager.tabs.repositories'] },
] as const;

function Count({ n }: { n?: number }) {
  if (!n) return null;
  return <span className="ml-1.5 font-mono text-[10px] opacity-60">{n}</span>;
}

export function PluginSections() {
  const installed = useQuery(pluginQueries.list()).data?.length;
  const updates = useQuery(pluginQueries.updates()).data?.updates.length;
  const repositories = useQuery(pluginQueries.repositories()).data?.length;
  const counts: Record<(typeof SECTIONS)[number]['to'], number | undefined> = {
    '/plugins': installed,
    '/plugins/catalogue': undefined,
    '/plugins/updates': updates,
    '/plugins/repositories': repositories,
  };

  return (
    <nav
      aria-label={m['plugin.manager.tabs.label']()}
      className="flex flex-wrap items-center gap-1.5"
    >
      {SECTIONS.map((section) => (
        <Link
          key={section.to}
          to={section.to}
          activeOptions={{ exact: 'exact' in section }}
          activeProps={{ className: chipClass(true) }}
          inactiveProps={{ className: chipClass(false) }}
        >
          {section.label()}
          <Count n={counts[section.to]} />
        </Link>
      ))}
    </nav>
  );
}
