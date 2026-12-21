import type { Instance } from '@/api/instance';
import { majorLabel, useJavaRuntimes } from '@/features/java';
import { m } from '@/paraglide/messages.js';

import { useLoaderName } from './catalog';

export function useInstanceFacts(instance: Instance) {
  const loader = useLoaderName(instance.loader);
  const runtime = useJavaRuntimes().data?.find(
    (item) => item.id === instance.javaRuntime,
  );

  return {
    loader: instance.loaderVersion
      ? `${loader} ${instance.loaderVersion}`
      : loader,
    java: runtime ? majorLabel(runtime.major) : undefined,
    memory: instance.memoryMax
      ? m['app.instances.overview.memory_value']({
          size: String(instance.memoryMax),
        })
      : undefined,
  };
}
