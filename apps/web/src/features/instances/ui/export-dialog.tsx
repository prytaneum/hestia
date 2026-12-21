import { useSelector } from '@tanstack/react-form';
import { useMemo, useState } from 'react';

import type { ExportFormat, ExportTree, Instance } from '@/api/instance';
import { dialogApi } from '@/api/native/dialog';
import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { QueryState } from '@/components/query-state';
import { RadioCard } from '@/components/radio-card';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { FieldLabel } from '@/components/ui/field';
import { RadioGroup } from '@/components/ui/radio-group';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  archiveName,
  buildTree,
  formatHint,
  includedPaths,
  initialSelection,
  pickedByFolder,
  withExtension,
} from '../model/export';
import {
  useExportFormats,
  useExportInstance,
  useExportTree,
} from '../queries/exports';
import { useExportDialog } from '../store';
import { ExportTreeView } from './export-dialog-tree';

const DEFAULT_VERSION = '1.0.0';

export function ExportDialog() {
  const { isOpen, target, close } = useExportDialog();

  return (
    <Dialog
      open={isOpen}
      onOpenChange={(next) => {
        if (!next) close();
      }}
    >
      <DialogContent className="flex max-h-[85vh] flex-col gap-0 overflow-hidden p-0 sm:max-w-3xl">
        {target && (
          <>
            <DialogHeader className="border-b border-border px-5 pt-5 pb-3">
              <DialogTitle>
                {m['app.instances.export.title']({ name: target.name })}
              </DialogTitle>
              <DialogDescription>
                {m['app.instances.export.description']()}
              </DialogDescription>
            </DialogHeader>
            {isOpen && (
              <ExportBody key={target.id} instance={target} onClose={close} />
            )}
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}

function ExportBody({
  instance,
  onClose,
}: {
  instance: Instance;
  onClose: () => void;
}) {
  const formats = useExportFormats();
  const tree = useExportTree(instance.id);

  return (
    <QueryState query={formats} pending={<Skeleton className="m-5 h-72" />}>
      {(list: ExportFormat[]) => (
        <QueryState query={tree} pending={<Skeleton className="m-5 h-72" />}>
          {(files: ExportTree) => (
            <ExportForm
              instance={instance}
              formats={list}
              tree={files}
              onClose={onClose}
            />
          )}
        </QueryState>
      )}
    </QueryState>
  );
}

function ExportForm({
  instance,
  formats,
  tree,
  onClose,
}: {
  instance: Instance;
  formats: ExportFormat[];
  tree: ExportTree;
  onClose: () => void;
}) {
  const exportInstance = useExportInstance(instance.id);
  const nodes = useMemo(() => buildTree(tree.entries), [tree]);
  const [selected, setSelected] = useState(() => initialSelection(tree));
  const picked = useMemo(
    () => pickedByFolder(tree.entries, selected),
    [tree, selected],
  );
  const total = picked.get('') ?? { count: 0, size: 0 };

  const form = useAppForm({
    defaultValues: {
      format: formats[0]?.id ?? '',
      name: instance.name,
      version: DEFAULT_VERSION,
    },
    onSubmit: async ({ value }) => {
      const format = formats.find((entry) => entry.id === value.format);
      if (!format || exportInstance.isPending) return;
      const name = value.name.trim() || instance.name;
      const target = await dialogApi.saveFile(
        m['app.instances.export.save_title'](),
        archiveName(name, format.extension),
        [{ name: format.name, extensions: [format.extension] }],
      );
      if (!target) return;
      const dest = withExtension(target, format.extension);
      exportInstance.mutate(
        {
          format: format.id,
          dest,
          include: includedPaths(nodes, selected, picked),
          name,
          version: value.version.trim() || DEFAULT_VERSION,
        },
        { onSuccess: onClose },
      );
    },
  });
  const values = useSelector(form.store, (state) => state.values);
  const format = formats.find((entry) => entry.id === values.format);

  return (
    <form
      className="flex min-h-0 flex-1 flex-col"
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <div className="grid min-h-0 flex-1 grid-cols-[17rem_minmax(0,1fr)]">
        <div className="flex flex-col gap-5 overflow-y-auto border-r border-border p-5">
          <div className="flex flex-col gap-2">
            <FieldLabel>{m['app.instances.export.format_label']()}</FieldLabel>
            <RadioGroup
              value={values.format}
              onValueChange={(value) =>
                form.setFieldValue('format', value as string)
              }
            >
              {formats.map((entry) => (
                <RadioCard
                  key={entry.id}
                  id={`export-format-${entry.id}`}
                  value={entry.id}
                  title={entry.name}
                  description={formatHint(entry.id)}
                />
              ))}
            </RadioGroup>
          </div>
          {format?.versioned && (
            <div className="flex flex-col gap-4">
              <form.AppField name="name">
                {(field) => (
                  <field.TextField
                    id="export-name"
                    label={m['app.instances.export.name_label']()}
                  />
                )}
              </form.AppField>
              <form.AppField name="version">
                {(field) => (
                  <field.TextField
                    id="export-version"
                    label={m['app.instances.export.version_label']()}
                    placeholder={DEFAULT_VERSION}
                  />
                )}
              </form.AppField>
            </div>
          )}
        </div>
        <div className="flex min-h-0 flex-col">
          <div className="flex h-10 shrink-0 items-center justify-between border-b border-border px-4">
            <span className="text-xs font-medium">
              {m['app.instances.export.files']()}
            </span>
            <span className="text-xs text-muted-foreground tabular-nums">
              {m['app.instances.export.summary']({
                count: String(total.count),
                size: formatBytes(total.size),
              })}
            </span>
          </div>
          <ExportTreeView
            nodes={nodes}
            selected={selected}
            picked={picked}
            onChange={setSelected}
          />
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-2 border-t border-border px-5 py-3">
        <div className="mr-auto min-w-0">
          <ErrorText error={exportInstance.error} />
        </div>
        <Button type="button" variant="outline" onClick={onClose}>
          {m['app.action.cancel']()}
        </Button>
        <Button
          type="submit"
          variant="ember"
          disabled={!format || exportInstance.isPending}
        >
          {exportInstance.isPending && <Spinner data-icon="inline-start" />}
          {m['app.instances.export.submit']()}
        </Button>
      </div>
    </form>
  );
}
