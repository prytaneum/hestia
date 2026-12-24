import {
  ArrowLeftIcon,
  FunnelSimpleIcon,
  InfoIcon,
  SidebarSimpleIcon,
  SquaresFourIcon,
} from '@phosphor-icons/react';
import { type RefObject, useEffect, useRef, useState } from 'react';

import type {
  ContentKind,
  Environment,
  InstallRequest,
  Project,
  ProviderId,
} from '@/api/content';
import { SideNav } from '@/components/side-nav';
import {
  type SidebarDialogItem,
  SidebarDialogMain,
  SidebarDialogRoot,
} from '@/components/sidebar-dialog';
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import {
  activeFilters,
  DEFAULT_FILTERS,
  groupCategories,
  pickedCategories,
  supportedSort,
} from '../model/filters';
import { type ContentHost, hostScope, instanceStore } from '../model/host';
import { lacksKey } from '../model/keys';
import { kindIcon, kindLabel } from '../model/kinds';
import { useCategories, useInstallStates } from '../queries/browse';
import { useInstallContent } from '../queries/files';
import { useProviders } from '../queries/providers';
import { useBrowseSidebar } from '../store';
import { BrowseFilters } from './browse-filters';
import { InstallAction } from './browse-install-action';
import { ProjectView } from './browse-project';
import { ProjectFacts } from './browse-project-facts';
import { ProjectVersions } from './browse-project-versions';
import { BrowseSession } from './browse-session';
import { BrowseView } from './browse-view';

export const BROWSE_ALL = 'all';

export type BrowseSection = ContentKind | typeof BROWSE_ALL;

const NO_STORE = instanceStore('');

interface BrowseOptions {
  kinds: readonly ContentKind[];
  onSectionChange: (section: BrowseSection) => void;
  host: ContentHost | null;
  catalog?: string | null;
  world?: string;
  environment?: Environment;
  packAction?: string;
  onInstallPack?: (project: Project) => void;
  installingPack?: InstallRequest;
}

export function BrowseDialog({
  section,
  onClose,
  ...options
}: BrowseOptions & {
  section: BrowseSection | null;
  onClose: () => void;
}) {
  const open = section !== null;
  const [shown, setShown] = useState(section);
  const [wasOpen, setWasOpen] = useState(open);
  const [project, setProject] = useState<Project | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);

  if (section !== null && section !== shown) setShown(section);
  if (open !== wasOpen) {
    setWasOpen(open);
    if (open) setProject(null);
  }

  return (
    <SidebarDialogRoot
      open={open}
      onOpenChange={(next, details) => {
        if (next) return;
        if (project && details.reason === 'escape-key') {
          details.cancel();
          setProject(null);
          return;
        }
        onClose();
      }}
      title={m['app.content.browse_title']()}
      description={m['app.content.browse_description']()}
      initialFocus={searchRef}
    >
      <BrowseContent
        {...options}
        section={shown ?? options.kinds[0]}
        project={project}
        onProjectChange={setProject}
        searchRef={searchRef}
      />
    </SidebarDialogRoot>
  );
}

function BrowseContent({
  kinds,
  section,
  onSectionChange,
  host,
  catalog = host?.store.catalog ?? null,
  world,
  environment = host?.environment,
  packAction = m['app.content.install_pack'](),
  onInstallPack,
  installingPack,
  project,
  onProjectChange,
  searchRef,
}: BrowseOptions & {
  section: BrowseSection;
  project: Project | null;
  onProjectChange: (project: Project | null) => void;
  searchRef: RefObject<HTMLInputElement | null>;
}) {
  const defaults = { ...DEFAULT_FILTERS, environment: environment ?? null };
  const [since] = useState(() => Date.now());
  const [text, setText] = useState('');
  const [filters, setFilters] = useState(defaults);
  const [selectedProvider, setProvider] = useState<ProviderId | null>(null);
  const { collapsed, setCollapsed } = useBrowseSidebar();
  const backRef = useRef<HTMLButtonElement>(null);
  const returnRef = useRef<Element | null>(null);

  const viewing = project !== null;
  useEffect(() => {
    if (!viewing) return;
    backRef.current?.focus();
    return () => {
      const target = returnRef.current;
      if (target instanceof HTMLElement && target.isConnected) {
        requestAnimationFrame(() => target.focus({ preventScroll: true }));
      }
    };
  }, [viewing]);

  const active = section === BROWSE_ALL ? kinds : [section];
  const single = active.length === 1 ? active[0] : null;
  const packs = single === 'modpack';
  const providers = useProviders(catalog);
  const offering = (providers.data ?? []).filter((provider) =>
    active.some((kind) => provider.kinds.includes(kind)),
  );
  const info =
    offering.find((provider) => provider.id === selectedProvider) ??
    offering[0];
  const usable = info !== undefined && !lacksKey(info);

  const categories = useCategories(
    catalog,
    info?.id ?? '',
    single ?? 'mod',
    usable && single !== null,
  );
  const groups = groupCategories(
    usable && single !== null ? (categories.data ?? []) : [],
  );
  const byEnvironment = usable && info.environment;
  const applied = activeFilters({
    filters,
    defaults,
    groups,
    environment: byEnvironment,
  });
  const clear = () => setFilters({ ...defaults, sort: filters.sort });

  const tracked = active.filter(
    (kind) => kind !== 'world' && kind !== 'modpack',
  );
  const store = host?.store ?? NO_STORE;
  const states = useInstallStates(store, host ? tracked : [], world);
  const install = useInstallContent(store);
  const installProject = (item: Project, versionId?: string) =>
    install.mutate({
      folder: { kind: item.kind, world },
      request: { provider: item.provider, projectId: item.id, versionId },
      title: item.title,
      iconUrl: item.iconUrl,
    });

  const target = packs || !host ? {} : host.target;
  const scope = packs ? null : hostScope(host, active);

  const selectSection = (next: BrowseSection) => {
    onProjectChange(null);
    if (next === section) return;
    setFilters({ ...filters, categories: [] });
    onSectionChange(next);
  };

  const actionFor = (item: Project, inList: boolean) => {
    const look = inList
      ? ({ variant: 'outline', size: 'sm' } as const)
      : ({ variant: 'default', size: 'default' } as const);
    if (packs) {
      const installing =
        installingPack?.provider === item.provider &&
        installingPack.projectId === item.id;
      return (
        <Button
          {...look}
          disabled={!onInstallPack || installingPack !== undefined}
          onClick={() => onInstallPack?.(item)}
        >
          {installing && <Spinner data-icon="inline-start" />}
          {packAction}
        </Button>
      );
    }
    if (!host) return null;
    return (
      <InstallAction
        {...look}
        state={states.stateOf(item)}
        onInstall={() => installProject(item)}
      />
    );
  };

  const items: SidebarDialogItem<BrowseSection>[] = kinds.map((id) => ({
    id,
    label: kindLabel[id],
    icon: kindIcon[id],
  }));
  if (kinds.length > 1) {
    items.unshift({
      id: BROWSE_ALL,
      label: m['app.content.all'],
      icon: SquaresFourIcon,
    });
  }
  const label = single ? kindLabel[single]() : m['app.content.all']();
  const reveal = project
    ? m['app.content.sidebar.details']()
    : m['app.content.sidebar.filters']();
  const toggle = collapsed
    ? m['app.content.sidebar.expand']()
    : m['app.content.sidebar.collapse']();

  return (
    <>
      <SideNav
        items={items}
        active={section}
        onSelect={selectSection}
        collapsed={collapsed}
      >
        {collapsed ? (
          <div className="border-t p-2">
            <Button
              variant="ghost"
              size="icon"
              aria-label={reveal}
              title={reveal}
              onClick={() => setCollapsed(false)}
            >
              {project ? <InfoIcon /> : <FunnelSimpleIcon />}
            </Button>
          </div>
        ) : (
          <ScrollArea className="min-h-0 w-[calc(13rem-1px)] flex-1 border-t">
            {project ? (
              <ProjectFacts catalog={catalog} project={project} />
            ) : (
              <BrowseFilters
                filters={filters}
                onChange={setFilters}
                groups={groups}
                loading={usable && single !== null && categories.isPending}
                environment={byEnvironment}
                canHideInstalled={host !== null && tracked.length > 0}
                active={applied.length}
                onClear={clear}
              />
            )}
          </ScrollArea>
        )}
      </SideNav>
      <SidebarDialogMain
        header={
          <>
            <Button
              variant="ghost"
              size="icon-sm"
              className="-ml-1.5 aria-expanded:not-hover:bg-transparent"
              aria-label={toggle}
              aria-expanded={!collapsed}
              title={toggle}
              onClick={() => setCollapsed(!collapsed)}
            >
              <SidebarSimpleIcon />
            </Button>
            {project && (
              <Button
                ref={backRef}
                variant="ghost"
                size="icon-sm"
                aria-label={m['app.content.back']()}
                title={m['app.content.back']()}
                onClick={() => onProjectChange(null)}
              >
                <ArrowLeftIcon />
              </Button>
            )}
            <Breadcrumb className="min-w-0">
              <BreadcrumbList className="flex-nowrap">
                <BreadcrumbItem className="min-w-0">
                  <span className="truncate">
                    {world ?? host?.name ?? m['app.content.browse_title']()}
                  </span>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem className="shrink-0">
                  {project ? (
                    <BreadcrumbLink
                      render={
                        <button
                          type="button"
                          onClick={() => onProjectChange(null)}
                        />
                      }
                    >
                      {label}
                    </BreadcrumbLink>
                  ) : (
                    <BreadcrumbPage>{label}</BreadcrumbPage>
                  )}
                </BreadcrumbItem>
                {project && (
                  <>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem className="min-w-0">
                      <BreadcrumbPage className="truncate">
                        {project.title}
                      </BreadcrumbPage>
                    </BreadcrumbItem>
                  </>
                )}
              </BreadcrumbList>
            </Breadcrumb>
          </>
        }
      >
        <div className="relative min-h-0 flex-1">
          <div inert={viewing} className="flex h-full flex-col p-6 pb-4">
            <BrowseView
              searchRef={searchRef}
              catalog={catalog}
              kinds={active}
              offering={offering}
              provider={info}
              onProviderChange={(id) => {
                setProvider(id);
                setFilters({ ...filters, categories: [] });
              }}
              error={providers.error}
              text={text}
              onTextChange={setText}
              query={{
                target,
                sort: supportedSort(filters.sort, info),
                categories: pickedCategories(groups, filters.categories),
                environment: byEnvironment ? filters.environment : null,
              }}
              onSortChange={(sort) => setFilters({ ...filters, sort })}
              shown={(item) =>
                !filters.hideInstalled || !states.isInstalled(item)
              }
              scope={scope}
              applied={applied}
              showApplied={collapsed}
              onFiltersChange={setFilters}
              onClear={clear}
              actionFor={(item) => actionFor(item, true)}
              onOpen={(item) => {
                returnRef.current = document.activeElement;
                onProjectChange(item);
              }}
            />
          </div>
          {project && (
            <div className="absolute inset-0 bg-popover">
              <ProjectView
                key={`${project.provider}:${project.id}`}
                catalog={catalog}
                project={project}
                showKind={single === null}
                action={actionFor(project, false)}
                versions={
                  host &&
                  !packs && (
                    <ProjectVersions
                      catalog={catalog}
                      project={project}
                      target={target}
                      installedVersion={states.installedVersion(project)}
                      pending={states.pendingOf(project)}
                      onInstall={(versionId) =>
                        installProject(project, versionId)
                      }
                    />
                  )
                }
              />
            </div>
          )}
        </div>
        {host && <BrowseSession store={host.store} since={since} />}
      </SidebarDialogMain>
    </>
  );
}
