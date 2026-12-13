import {
  DesktopIcon,
  FolderSimpleIcon,
  type Icon,
  PackageIcon,
} from '@phosphor-icons/react';

import type { RuntimeSource } from '@/api/java';

export const sourceIcon: Record<RuntimeSource['kind'], Icon> = {
  managed: PackageIcon,
  custom: FolderSimpleIcon,
  detected: DesktopIcon,
};
