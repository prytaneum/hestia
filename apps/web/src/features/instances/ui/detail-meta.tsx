import { PackageIcon } from '@phosphor-icons/react';

import type { Instance } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

import { useInstanceFacts } from '../queries/facts';
import { usePack, usePackUpdate } from '../queries/packs';

export function DetailMeta({ instance }: { instance: Instance }) {
  const facts = useInstanceFacts(instance);
  const pack = usePack(instance.id).data;
  const update = usePackUpdate(instance.id, Boolean(pack?.versionId)).data;
  const parts = [
    facts.loader,
    instance.gameVersion,
    facts.java ?? m['app.instances.meta.java_auto'](),
    facts.memory,
  ];

  return (
    <>
      <span className="truncate">{parts.filter(Boolean).join(' · ')}</span>
      {pack && (
        <span className="flex min-w-0 items-center gap-1.5 text-xs">
          <PackageIcon className="shrink-0" />
          <span className="truncate">
            {m['app.instances.meta.pack']({
              name: pack.name,
              version: pack.version,
            })}
          </span>
          {update && (
            <span className="shrink-0 font-medium text-ember">
              · {m['app.instances.meta.pack_update']()}
            </span>
          )}
        </span>
      )}
    </>
  );
}
