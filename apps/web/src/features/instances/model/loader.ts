import { LOADER_KINDS, type LoaderKind } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

export const LOADERS = LOADER_KINDS;

export const loaderLabel: Record<LoaderKind, () => string> = {
  vanilla: m['app.instances.loader.vanilla'],
  fabric: m['app.instances.loader.fabric'],
  quilt: m['app.instances.loader.quilt'],
  forge: m['app.instances.loader.forge'],
  neoforge: m['app.instances.loader.neoforge'],
};

export const loaderSummary: Record<LoaderKind, () => string> = {
  vanilla: m['app.instances.loader_summary.vanilla'],
  fabric: m['app.instances.loader_summary.fabric'],
  quilt: m['app.instances.loader_summary.quilt'],
  forge: m['app.instances.loader_summary.forge'],
  neoforge: m['app.instances.loader_summary.neoforge'],
};
