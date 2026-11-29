import { FileArrowUpIcon, type Icon } from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import { useDropzone } from '@/hooks/use-dropzone';
import { cn } from '@/lib/utils';

export function FileDropButton({
  icon: RowIcon = FileArrowUpIcon,
  title,
  hint,
  accept,
  multiple = false,
  pick,
  onFiles,
  className,
}: {
  icon?: Icon;
  title: ReactNode;
  hint?: ReactNode;
  accept: readonly string[];
  multiple?: boolean;
  pick: () => Promise<string[]>;
  onFiles: (paths: string[]) => void;
  className?: string;
}) {
  const take = (paths: string[]) => {
    if (paths.length > 0) onFiles(paths);
  };
  const { getRootProps, isDragActive } = useDropzone<HTMLButtonElement>({
    accept,
    multiple,
    onDrop: take,
  });

  return (
    <button
      {...getRootProps()}
      type="button"
      onClick={async () => take(await pick())}
      className={cn(
        'flex w-full items-center gap-3 border border-border border-dashed px-3 py-2.5 text-left outline-none transition-colors hover:bg-accent/50 focus-visible:ring-1 focus-visible:ring-ring',
        isDragActive && 'border-primary bg-primary/5',
        className,
      )}
    >
      <RowIcon className="size-4 shrink-0 text-muted-foreground" />
      <span className="min-w-0 flex-1">
        <span className="block truncate font-medium text-sm">{title}</span>
        {hint && (
          <span className="block truncate text-muted-foreground text-xs">
            {hint}
          </span>
        )}
      </span>
    </button>
  );
}
