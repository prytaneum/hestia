import { type ReactNode, useId } from 'react';

import { ENVIRONMENTS } from '@/api/content';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Skeleton } from '@/components/ui/skeleton';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { m } from '@/paraglide/messages.js';

import {
  type CategoryGroup,
  categoryGroupLabel,
  environmentLabel,
  type BrowseFilters as Filters,
} from '../model/filters';

const ANY = 'any';
const SKELETON_KEYS = ['a', 'b', 'c', 'd', 'e', 'f'];

export function BrowseFilters({
  filters,
  onChange,
  groups,
  loading,
  environment,
  canHideInstalled,
  active,
  onClear,
}: {
  filters: Filters;
  onChange: (filters: Filters) => void;
  groups: CategoryGroup[];
  loading: boolean;
  environment: boolean;
  canHideInstalled: boolean;
  active: number;
  onClear: () => void;
}) {
  const set = (patch: Partial<Filters>) => onChange({ ...filters, ...patch });
  if (!canHideInstalled && !environment && !loading && groups.length === 0) {
    return null;
  }

  return (
    <div className="flex flex-col gap-4 px-3 py-2.5">
      <div className="flex flex-col gap-1">
        <div className="flex h-6 items-center justify-between">
          <h3 className="px-1 text-xs font-medium">
            {m['app.content.filters']()}
          </h3>
          {active > 0 && (
            <Button
              variant="ghost"
              size="xs"
              className="text-muted-foreground"
              onClick={onClear}
            >
              {m['app.content.filters_clear_count']({ count: String(active) })}
            </Button>
          )}
        </div>
        {canHideInstalled && (
          <CheckRow
            checked={filters.hideInstalled}
            onChange={(hideInstalled) => set({ hideInstalled })}
          >
            {m['app.content.hide_installed']()}
          </CheckRow>
        )}
      </div>
      {environment && (
        <FilterSection title={m['app.content.environment.label']()}>
          <ToggleGroup
            variant="outline"
            size="sm"
            spacing={0}
            className="w-full"
            aria-label={m['app.content.environment.label']()}
            value={[filters.environment ?? ANY]}
            onValueChange={([value]) => {
              if (value === undefined) return;
              set({
                environment:
                  ENVIRONMENTS.find((item) => item === value) ?? null,
              });
            }}
          >
            <ToggleGroupItem value={ANY} className="flex-1">
              {m['app.content.environment.any']()}
            </ToggleGroupItem>
            {ENVIRONMENTS.map((value) => (
              <ToggleGroupItem key={value} value={value} className="flex-1">
                {environmentLabel[value]()}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </FilterSection>
      )}
      {loading && (
        <div className="flex flex-col gap-2 px-1">
          {SKELETON_KEYS.map((key) => (
            <Skeleton key={key} className="h-5" />
          ))}
        </div>
      )}
      {groups.map(([group, items]) => (
        <FilterSection key={group ?? ''} title={categoryGroupLabel(group)}>
          <div>
            {items.map((category) => (
              <CheckRow
                key={category.id}
                checked={filters.categories.includes(category.id)}
                onChange={(checked) =>
                  set({
                    categories: checked
                      ? [...filters.categories, category.id]
                      : filters.categories.filter((id) => id !== category.id),
                  })
                }
              >
                {category.name}
              </CheckRow>
            ))}
          </div>
        </FilterSection>
      ))}
    </div>
  );
}

function FilterSection({
  title,
  children,
}: {
  title: string;
  children: ReactNode;
}) {
  return (
    <section className="flex flex-col gap-1.5">
      <h4 className="px-1 text-xs font-medium text-muted-foreground">
        {title}
      </h4>
      {children}
    </section>
  );
}

function CheckRow({
  checked,
  onChange,
  children,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  children: ReactNode;
}) {
  const id = useId();
  return (
    <div className="flex items-center gap-2 px-1 hover:bg-sidebar-accent">
      <Checkbox id={id} checked={checked} onCheckedChange={onChange} />
      <label htmlFor={id} className="min-w-0 flex-1 truncate py-1.5 text-xs">
        {children}
      </label>
    </div>
  );
}
