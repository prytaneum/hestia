import { useMutation } from '@tanstack/react-query';
import { useState } from 'react';

import type { FileEntry } from '@/api';
import type { NamePrompt } from '@/features/servers/dialogs';
import { archiveStem, freeName, joinPath } from '@/features/servers/lib';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';
import { filesMutations } from '@/queries/files';

export function useFileActions({
  id,
  path,
  names,
  onOpenFile,
}: {
  id: string;
  path: string;
  names: string[];
  onOpenFile: (file?: string) => void;
}) {
  const mkdir = useMutation(filesMutations.mkdir(id));
  const write = useMutation(filesMutations.write(id));
  const move = useMutation(filesMutations.move(id));
  const copy = useMutation(filesMutations.copy(id));
  const remove = useMutation(filesMutations.remove(id));
  const upload = useMutation(filesMutations.importFiles(id));
  const compress = useMutation(filesMutations.compress(id));
  const extract = useMutation(filesMutations.extract(id));

  const [prompt, setPrompt] = useState<NamePrompt | null>(null);
  const [removing, setRemoving] = useState<string[] | null>(null);
  const [selected, setSelected] = useState<Set<string> | null>(null);

  const busy =
    move.isPending ||
    copy.isPending ||
    remove.isPending ||
    upload.isPending ||
    compress.isPending ||
    extract.isPending;

  return {
    prompt,
    removing,
    selected,
    busy,
    uploading: upload.isPending,
    closePrompt: () => setPrompt(null),
    startSelecting: () => setSelected(new Set()),
    stopSelecting: () => setSelected(null),
    toggle: (entry: FileEntry) =>
      setSelected((prev) => {
        const next = new Set(prev);
        if (!next.delete(entry.path)) next.add(entry.path);
        return next;
      }),
    askRemove: (paths: string[]) => setRemoving(paths),
    cancelRemove: () => setRemoving(null),
    confirmRemove: () => {
      const paths = removing ?? [];
      setRemoving(null);
      setSelected(null);
      remove.mutate(paths);
    },
    importHere: (sources: string[]) => {
      if (sources.length === 0) return;
      upload.mutate(
        { path, sources },
        {
          onSuccess: () =>
            notify.success(
              m['server.files.uploaded']({ count: sources.length }),
            ),
        },
      );
    },
    askNewFile: () =>
      setPrompt({
        title: m['server.files.new_file'](),
        action: m['server.files.create'](),
        initial: '',
        taken: names,
        onSubmit: (name) => {
          const created = joinPath(path, name);
          write.mutate(
            { path: created, content: '' },
            { onSuccess: () => onOpenFile(created) },
          );
        },
      }),
    askNewFolder: () =>
      setPrompt({
        title: m['server.files.new_folder'](),
        action: m['server.files.create'](),
        initial: '',
        taken: names,
        onSubmit: (name) => mkdir.mutate(joinPath(path, name)),
      }),
    askCompress: (paths: string[], suggested: string) =>
      setPrompt({
        title: m['server.files.compress.title'](),
        action: m['server.files.action.compress'](),
        initial: freeName(`${suggested}.zip`, names),
        taken: names,
        onSubmit: (name) => {
          compress.mutate({ paths, to: joinPath(path, name) });
          setSelected(null);
        },
      }),
    askRename: (entry: FileEntry) =>
      setPrompt({
        title: m['server.files.action.rename'](),
        action: m['server.files.action.rename'](),
        initial: entry.name,
        taken: names,
        onSubmit: (name) =>
          move.mutate({ from: entry.path, to: joinPath(path, name) }),
      }),
    askMove: (entry: FileEntry) =>
      setPrompt({
        title: m['server.files.action.move'](),
        action: m['server.files.action.move'](),
        initial: entry.path,
        taken: [],
        path: true,
        onSubmit: (to) => move.mutate({ from: entry.path, to }),
      }),
    duplicate: (entry: FileEntry) =>
      copy.mutate({
        from: entry.path,
        to: joinPath(path, freeName(entry.name, names)),
      }),
    unpack: (entry: FileEntry) =>
      extract.mutate({
        from: entry.path,
        to: joinPath(path, freeName(archiveStem(entry.name), names)),
      }),
  };
}

export type FileActions = ReturnType<typeof useFileActions>;
