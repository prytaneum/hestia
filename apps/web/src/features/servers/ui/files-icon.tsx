import {
  FileCodeIcon,
  FileIcon,
  FileImageIcon,
  FileTextIcon,
  FileZipIcon,
  FolderIcon,
  FolderOpenIcon,
  type Icon,
} from '@phosphor-icons/react';
import { cn } from 'cn';

const kinds: [Icon, string[]][] = [
  [FileZipIcon, ['jar', 'zip', 'gz', 'tar', '7z', 'rar', 'mrpack']],
  [FileImageIcon, ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg']],
  [FileTextIcon, ['txt', 'log', 'md']],
  [
    FileCodeIcon,
    [
      'json',
      'json5',
      'yml',
      'yaml',
      'toml',
      'properties',
      'cfg',
      'conf',
      'ini',
      'xml',
      'js',
      'sh',
      'bat',
      'mcmeta',
      'mcfunction',
      'snbt',
    ],
  ],
];

const byExtension = new Map(
  kinds.flatMap(([icon, extensions]) =>
    extensions.map((extension) => [extension, icon] as const),
  ),
);

export function FileGlyph({
  name,
  directory = false,
  expanded = false,
}: {
  name: string;
  directory?: boolean;
  expanded?: boolean;
}) {
  const extension = name.slice(name.lastIndexOf('.') + 1).toLowerCase();
  const Glyph = directory
    ? expanded
      ? FolderOpenIcon
      : FolderIcon
    : (byExtension.get(extension) ?? FileIcon);

  return (
    <Glyph
      aria-hidden
      weight={directory ? 'fill' : 'regular'}
      className={cn(
        'size-4 shrink-0',
        directory ? 'text-amber' : 'text-muted-foreground',
      )}
    />
  );
}
