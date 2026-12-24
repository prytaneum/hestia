import { CubeIcon } from '@phosphor-icons/react';

import type { LoaderKind } from '@/api/instance';
import { PickerTile } from '@/components/picker-tile';
import { QueryState } from '@/components/query-state';
import { RadioGroup } from '@/components/ui/radio-group';
import { Skeleton } from '@/components/ui/skeleton';
import { symbolUrl } from '@/features/icons';
import { m } from '@/paraglide/messages.js';

import { loaderSummary, loaderSymbol } from '../model/loader';
import { useLoaders } from '../queries/catalog';

export function LoaderPicker({
  value,
  onChange,
}: {
  value: LoaderKind;
  onChange: (loader: LoaderKind) => void;
}) {
  const loaders = useLoaders();

  return (
    <section className="flex shrink-0 flex-col gap-2.5">
      <h3 className="text-xs font-medium">
        {m['app.instances.create.loader']()}
      </h3>
      <QueryState query={loaders} pending={<Skeleton className="h-28" />}>
        {(list) => (
          <RadioGroup
            aria-label={m['app.instances.create.loader']()}
            value={value}
            onValueChange={(next) => onChange(next as LoaderKind)}
            className="grid-cols-[repeat(auto-fit,minmax(4.5rem,1fr))]"
          >
            {list.map((info) => (
              <PickerTile
                key={info.id}
                value={info.id}
                label={info.name}
                src={symbolUrl(loaderSymbol(info.id))}
                icon={CubeIcon}
              />
            ))}
          </RadioGroup>
        )}
      </QueryState>
      <p className="text-xs text-muted-foreground">{loaderSummary(value)}</p>
    </section>
  );
}
