import type { LoaderKind } from '@/api/instance';
import { OptionSelect } from '@/components/option-select';
import { QueryState } from '@/components/query-state';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { m } from '@/paraglide/messages.js';

import { recommendedLoaderVersion } from '../model/loader';
import { useLoaderVersions } from '../queries/catalog';

export function LoaderVersionField({
  id,
  loader,
  game,
  value,
  onChange,
}: {
  id: string;
  loader: LoaderKind;
  game: string;
  value: string | null;
  onChange: (version: string) => void;
}) {
  const versions = useLoaderVersions(loader, game);

  return (
    <Field>
      <FieldLabel htmlFor={id}>
        {m['app.instances.loader_version.label']()}
      </FieldLabel>
      <QueryState
        query={versions}
        pending={
          <OptionSelect
            id={id}
            options={[]}
            value={null}
            onChange={onChange}
            disabled
          />
        }
      >
        {(list) => {
          const recommended = recommendedLoaderVersion(list)?.id;
          return (
            <OptionSelect
              id={id}
              className="w-64"
              options={list.map((version) => ({
                value: version.id,
                label:
                  version.id === recommended
                    ? m['app.instances.loader_version.recommended']({
                        version: version.id,
                      })
                    : version.id,
              }))}
              value={value ?? recommended ?? null}
              onChange={onChange}
            />
          );
        }}
      </QueryState>
      <FieldDescription>
        {m['app.instances.loader_version.hint']()}
      </FieldDescription>
    </Field>
  );
}
