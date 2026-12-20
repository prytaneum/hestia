import {
  DesktopIcon,
  FolderSimpleIcon,
  type Icon,
  PackageIcon,
} from '@phosphor-icons/react';

import type { Runtime, RuntimeSource, Vendor } from '@/api/java';
import { m } from '@/paraglide/messages.js';

export const vendorLabel: Record<Vendor, () => string> = {
  mojang: m['app.settings.java.vendor.mojang'],
  adoptium: m['app.settings.java.vendor.adoptium'],
  zulu: m['app.settings.java.vendor.zulu'],
};

const sourceLabel: Record<'managed' | 'custom', () => string> = {
  managed: m['app.settings.java.source.managed'],
  custom: m['app.settings.java.source.custom'],
};

export function majorLabel(major: number): string {
  return m['app.settings.java.major']({ major: String(major) });
}

export function runtimeLabel(runtime: Runtime): string {
  return `${majorLabel(runtime.major)} (${runtime.version})`;
}

export function runtimeDetails(runtime: Runtime): string {
  if (runtime.source.kind === 'detected') return runtime.arch;
  return m['app.settings.java.details']({
    source: sourceLabel[runtime.source.kind](),
    arch: runtime.arch,
  });
}

export const sourceIcon: Record<RuntimeSource['kind'], Icon> = {
  managed: PackageIcon,
  custom: FolderSimpleIcon,
  detected: DesktopIcon,
};
