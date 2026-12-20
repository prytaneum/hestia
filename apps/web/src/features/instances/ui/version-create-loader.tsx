import { Radio } from '@base-ui/react/radio';
import { CubeIcon } from '@phosphor-icons/react';

import type { LoaderKind } from '@/api/instance';
import { QueryState } from '@/components/query-state';
import { RadioGroup } from '@/components/ui/radio-group';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import { symbolUrl } from '../model/icon';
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
              <Radio.Root
                key={info.id}
                value={info.id}
                className="group/loader flex h-28 cursor-pointer flex-col items-center justify-center gap-1 bg-muted/50 text-xs font-medium text-muted-foreground ring-offset-2 ring-offset-popover transition-colors outline-none hover:bg-muted hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring data-checked:bg-muted data-checked:text-foreground data-checked:ring-2 data-checked:ring-ember data-checked:focus-visible:ring-4 data-checked:focus-visible:ring-ember"
              >
                <LoaderSymbol loader={info.id} />
                {info.name}
              </Radio.Root>
            ))}
          </RadioGroup>
        )}
      </QueryState>
      <p className="text-xs text-muted-foreground">{loaderSummary(value)}</p>
    </section>
  );
}

function LoaderSymbol({ loader }: { loader: LoaderKind }) {
  const src = symbolUrl(loaderSymbol(loader));
  return src ? (
    <img
      src={src}
      alt=""
      className="size-14 scale-125 object-contain transition-transform duration-150 ease-out group-hover/loader:scale-[1.35] motion-reduce:transition-none"
    />
  ) : (
    <CubeIcon className="size-14 p-2" />
  );
}
