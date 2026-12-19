import { FunnelSimpleIcon } from '@phosphor-icons/react';

import {
  type ContentKind,
  ENVIRONMENTS,
  type ProviderInfo,
} from '@/api/content';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import {
  activeFilters,
  categoryGroupLabel,
  DEFAULT_FILTERS,
  environmentLabel,
  type BrowseFilters as Filters,
  groupCategories,
} from '../model/filters';
import { useCategories } from '../queries/browse';

const ANY = 'any';

export function BrowseFilters({
  kind,
  provider,
  filters,
  onChange,
  canHideInstalled,
}: {
  kind: ContentKind | null;
  provider: ProviderInfo;
  filters: Filters;
  onChange: (filters: Filters) => void;
  canHideInstalled: boolean;
}) {
  const categories = useCategories(
    provider.id,
    kind ?? 'mod',
    provider.available && kind !== null,
  );
  const groups = groupCategories(categories.data ?? []);
  const active = activeFilters(filters);
  const set = (patch: Partial<Filters>) => onChange({ ...filters, ...patch });
  const toggleCategory = (id: string, checked: boolean) =>
    set({
      categories: checked
        ? [...filters.categories, id]
        : filters.categories.filter((item) => item !== id),
    });

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={<Button variant={active ? 'secondary' : 'outline'} />}
      >
        <FunnelSimpleIcon data-icon="inline-start" />
        {m['app.content.filters']()}
        {active > 0 && <Badge>{active}</Badge>}
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-56">
        {kind !== null && categories.isPending && (
          <DropdownMenuGroup>
            <DropdownMenuItem disabled>
              <Spinner />
            </DropdownMenuItem>
          </DropdownMenuGroup>
        )}
        {groups.length > 0 && (
          <DropdownMenuGroup>
            {groups.map(([group, items]) => {
              const picked = items.filter((item) =>
                filters.categories.includes(item.id),
              ).length;
              return (
                <DropdownMenuSub key={group ?? ''}>
                  <DropdownMenuSubTrigger>
                    {categoryGroupLabel(group)}
                    {picked > 0 && (
                      <Badge variant="secondary" className="ml-auto">
                        {picked}
                      </Badge>
                    )}
                  </DropdownMenuSubTrigger>
                  <DropdownMenuSubContent className="max-h-80">
                    <DropdownMenuGroup>
                      {items.map((category) => (
                        <DropdownMenuCheckboxItem
                          key={category.id}
                          checked={filters.categories.includes(category.id)}
                          onCheckedChange={(checked) =>
                            toggleCategory(category.id, checked)
                          }
                        >
                          {category.name}
                        </DropdownMenuCheckboxItem>
                      ))}
                    </DropdownMenuGroup>
                  </DropdownMenuSubContent>
                </DropdownMenuSub>
              );
            })}
          </DropdownMenuGroup>
        )}
        {provider.environment && (
          <>
            <DropdownMenuSeparator />
            <DropdownMenuGroup>
              <DropdownMenuLabel>
                {m['app.content.environment.label']()}
              </DropdownMenuLabel>
              <DropdownMenuRadioGroup
                value={filters.environment ?? ANY}
                onValueChange={(value: string) =>
                  set({
                    environment:
                      ENVIRONMENTS.find((item) => item === value) ?? null,
                  })
                }
              >
                <DropdownMenuRadioItem value={ANY}>
                  {m['app.content.environment.any']()}
                </DropdownMenuRadioItem>
                {ENVIRONMENTS.map((value) => (
                  <DropdownMenuRadioItem key={value} value={value}>
                    {environmentLabel[value]()}
                  </DropdownMenuRadioItem>
                ))}
              </DropdownMenuRadioGroup>
            </DropdownMenuGroup>
          </>
        )}
        {canHideInstalled && (
          <>
            <DropdownMenuSeparator />
            <DropdownMenuGroup>
              <DropdownMenuCheckboxItem
                checked={filters.hideInstalled}
                onCheckedChange={(hideInstalled) => set({ hideInstalled })}
              >
                {m['app.content.hide_installed']()}
              </DropdownMenuCheckboxItem>
            </DropdownMenuGroup>
          </>
        )}
        {active > 0 && (
          <>
            <DropdownMenuSeparator />
            <DropdownMenuGroup>
              <DropdownMenuItem
                onClick={() =>
                  onChange({ ...DEFAULT_FILTERS, sort: filters.sort })
                }
              >
                {m['app.content.filters_clear']()}
              </DropdownMenuItem>
            </DropdownMenuGroup>
          </>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
