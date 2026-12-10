import { MagnifyingGlassIcon, PlugsIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import type { PluginInfo } from '@/api';
import { Notice } from '@/components/display/warning-notice';
import { Empty } from '@/components/layout/empty';
import { Section } from '@/components/layout/page';
import { useSearch } from '@/components/layout/search-context';
import { buttonVariants } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';
import { pluginQueries } from '@/queries/plugin';
import { OpenInspector, PLUGIN_GRID, PluginManager } from '../components';
import { useDeveloperMode } from '../hooks';
import { InstallFromDirectory } from '../review';
import { InstalledCard } from './card';

function matches(plugin: PluginInfo, needle: string): boolean {
  return [plugin.name, plugin.summary ?? '', plugin.id].some((field) =>
    field.toLowerCase().includes(needle),
  );
}

const byName = (a: PluginInfo, b: PluginInfo) =>
  (a.name || a.id).localeCompare(b.name || b.id);

function Grid({ plugins }: { plugins: PluginInfo[] }) {
  return (
    <div className={PLUGIN_GRID}>
      {plugins.map((plugin) => (
        <InstalledCard key={plugin.id} plugin={plugin} />
      ))}
    </div>
  );
}

export function PluginsPage() {
  const { data, isPending } = useQuery(pluginQueries.list());
  const developer = useDeveloperMode();
  const { query } = useSearch();
  const needle = query.trim().toLowerCase();
  const shown = (data ?? [])
    .filter((plugin) => matches(plugin, needle))
    .sort(byName);
  const builtins = shown.filter((plugin) => plugin.kind === 'builtin');
  const added = shown.filter((plugin) => plugin.kind !== 'builtin');

  return (
    <PluginManager
      search
      searchPlaceholder={m['app.search.plugins']()}
      actions={
        developer && (
          <>
            <OpenInspector />
            <InstallFromDirectory />
          </>
        )
      }
      loading={isPending}
    >
      {developer && (
        <Notice message={m['plugin.manager.install.directory.notice']()} />
      )}
      {needle && shown.length === 0 ? (
        <Empty className="flex-1" icon={MagnifyingGlassIcon}>
          {m['plugin.manager.catalogue.noMatches']()}
        </Empty>
      ) : (
        <div className="flex flex-1 flex-col gap-8">
          {builtins.length > 0 && (
            <Section
              title={m['plugin.manager.installed.builtin']()}
              count={builtins.length}
            >
              <Grid plugins={builtins} />
            </Section>
          )}
          <Section
            title={m['plugin.manager.installed.added']()}
            count={added.length}
            className="flex flex-1 flex-col"
          >
            {added.length > 0 ? (
              <Grid plugins={added} />
            ) : (
              <Empty
                className="flex-1"
                icon={PlugsIcon}
                description={m['plugin.manager.installed.emptyHint']()}
                action={
                  <Link
                    to="/plugins/catalogue"
                    className={buttonVariants({
                      variant: 'outline',
                      size: 'sm',
                    })}
                  >
                    {m['plugin.manager.installed.browse']()}
                  </Link>
                }
              >
                {m['plugin.manager.installed.empty']()}
              </Empty>
            )}
          </Section>
        </div>
      )}
    </PluginManager>
  );
}
