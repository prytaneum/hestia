import type { LoaderInfo, LoaderKind, LoaderVersion } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

const summaries: Partial<Record<LoaderKind, () => string>> = {
  vanilla: m['app.instances.loader_summary.vanilla'],
  fabric: m['app.instances.loader_summary.fabric'],
  quilt: m['app.instances.loader_summary.quilt'],
  forge: m['app.instances.loader_summary.forge'],
  neoforge: m['app.instances.loader_summary.neoforge'],
};

export function loaderSummary(id: LoaderKind): string | undefined {
  return summaries[id]?.();
}

export function loaderSymbol(id: LoaderKind): string {
  return id === 'vanilla' ? 'grass_block' : id;
}

export function findLoader(
  loaders: LoaderInfo[] | undefined,
  id: LoaderKind,
): LoaderInfo | undefined {
  return loaders?.find((loader) => loader.id === id);
}

export function recommendedLoaderVersion(
  versions: LoaderVersion[],
): LoaderVersion | undefined {
  return versions.find((version) => version.stable) ?? versions[0];
}
