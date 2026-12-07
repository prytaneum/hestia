import {
  ArrowClockwiseIcon,
  ArrowSquareOutIcon,
  CheckIcon,
  CopyIcon,
  DownloadSimpleIcon,
  FolderOpenIcon,
  GearSixIcon,
  type Icon,
  InfoIcon,
  MagnifyingGlassIcon,
  PencilSimpleIcon,
  PlayIcon,
  PlusIcon,
  PowerIcon,
  StopIcon,
  TrashIcon,
  UploadSimpleIcon,
  WarningIcon,
} from '@phosphor-icons/react';

const ICONS: Readonly<Record<string, Icon>> = {
  check: CheckIcon,
  copy: CopyIcon,
  delete: TrashIcon,
  download: DownloadSimpleIcon,
  edit: PencilSimpleIcon,
  folder: FolderOpenIcon,
  info: InfoIcon,
  link: ArrowSquareOutIcon,
  play: PlayIcon,
  plus: PlusIcon,
  power: PowerIcon,
  refresh: ArrowClockwiseIcon,
  search: MagnifyingGlassIcon,
  settings: GearSixIcon,
  stop: StopIcon,
  upload: UploadSimpleIcon,
  warning: WarningIcon,
};

/** The glyph for a plugin's plain icon name; a name Hestia does not know draws nothing. */
export const iconNamed = (name: string | undefined): Icon | undefined =>
  name !== undefined && Object.hasOwn(ICONS, name) ? ICONS[name] : undefined;
