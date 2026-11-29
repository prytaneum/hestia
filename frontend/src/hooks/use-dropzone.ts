import { useCallback, useMemo, useRef, useSyncExternalStore } from 'react';
import {
  activeDropzone,
  type Dropzone,
  registerDropzone,
  subscribeDropzone,
} from '@/lib/file-drop';

interface DropzoneOptions {
  accept: readonly string[];
  onDrop: (paths: string[]) => void;
  multiple?: boolean;
  disabled?: boolean;
  label?: string;
}

export function useDropzone<T extends Element = HTMLElement>(
  options: DropzoneOptions,
) {
  const latest = useRef(options);
  latest.current = options;

  const zone = useMemo<Dropzone>(
    () => ({
      get accept() {
        return latest.current.accept;
      },
      get multiple() {
        return latest.current.multiple ?? true;
      },
      get label() {
        return latest.current.label;
      },
      onDrop: (paths) => latest.current.onDrop(paths),
    }),
    [],
  );

  const disabled = options.disabled ?? false;
  const ref = useCallback(
    (element: T | null) =>
      element && !disabled ? registerDropzone(element, zone) : undefined,
    [zone, disabled],
  );

  const isDragActive = useSyncExternalStore(
    subscribeDropzone,
    () => activeDropzone() === zone,
  );

  return { getRootProps: () => ({ ref }), isDragActive };
}
