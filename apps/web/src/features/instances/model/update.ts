import type { Instance, InstanceUpdate } from '@/api/instance';

export function instanceUpdate(
  instance: Instance,
  patch: Partial<InstanceUpdate>,
): InstanceUpdate {
  const next = {
    name: instance.name,
    gameVersion: instance.gameVersion,
    loader: instance.loader,
    loaderVersion: instance.loaderVersion,
    javaRuntime: instance.javaRuntime,
    memoryMax: instance.memoryMax,
    jvmArgs: instance.jvmArgs,
    resolution: instance.resolution,
    ...patch,
  };
  const versionChanged =
    next.gameVersion !== instance.gameVersion ||
    next.loader !== instance.loader;
  return versionChanged && !('loaderVersion' in patch)
    ? { ...next, loaderVersion: null }
    : next;
}
