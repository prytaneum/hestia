import { FileXIcon } from '@phosphor-icons/react';
import { useEffect, useState } from 'react';

import type { Server } from '@/api/server';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { QueryState } from '@/components/query-state';
import { SaveButton, SaveStatus } from '@/components/save/save-button';
import { useSaveState } from '@/components/save/use-save-state';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { Textarea } from '@/components/ui/textarea';
import { m } from '@/paraglide/messages.js';

import { encodeText, joinPath, type TextFile } from '../model/files';
import { useOpenFile, useWriteFile } from '../queries/files';
import { useFileDialog } from '../store';

export function FileEditorDialog({ server }: { server: Server }) {
  const { dialog, folder, file, close } = useFileDialog();
  const [dirty, setDirty] = useState(false);
  const [discarding, setDiscarding] = useState(false);
  const path = joinPath(folder, file?.name ?? '');

  const leave = () => {
    setDirty(false);
    setDiscarding(false);
    close();
  };

  return (
    <Dialog
      open={dialog === 'edit'}
      onOpenChange={(next) => {
        if (next) return;
        if (dirty) setDiscarding(true);
        else leave();
      }}
    >
      <DialogContent className="flex h-[80vh] flex-col sm:max-w-4xl">
        <DialogHeader className="pr-8">
          <DialogTitle className="truncate">{path}</DialogTitle>
        </DialogHeader>
        <FileContents
          key={path}
          server={server}
          path={path}
          onDirtyChange={setDirty}
        />
        <ConfirmDialog
          open={discarding}
          onOpenChange={setDiscarding}
          title={m['app.unsaved.title']()}
          description={m['app.unsaved.description']()}
          confirmLabel={m['app.action.discard']()}
          onConfirm={leave}
        />
      </DialogContent>
    </Dialog>
  );
}

interface FileProps {
  server: Server;
  path: string;
  onDirtyChange: (dirty: boolean) => void;
}

function FileContents(props: FileProps) {
  const query = useOpenFile(props.server, props.path);

  return (
    <QueryState query={query} pending={<Skeleton className="flex-1" />}>
      {(file) =>
        file ? (
          <TextEditor {...props} file={file} />
        ) : (
          <EmptyState
            className="flex-1"
            icon={<FileXIcon />}
            description={m['app.servers.files.unreadable']()}
          />
        )
      }
    </QueryState>
  );
}

function TextEditor({
  server,
  path,
  file,
  onDirtyChange,
}: FileProps & { file: TextFile }) {
  const write = useWriteFile(server);
  const save = useSaveState();
  const [text, setText] = useState(file.text);
  const [saved, setSaved] = useState(file.text);
  const dirty = text !== saved;

  const submit = () => {
    if (!dirty || write.isPending) return;
    void save.run(async () => {
      await write.mutateAsync({ path, text: encodeText(text, file.crlf) });
      setSaved(text);
    });
  };

  useEffect(() => onDirtyChange(dirty), [dirty, onDirtyChange]);

  return (
    <>
      <Textarea
        aria-label={path}
        autoFocus
        spellCheck={false}
        wrap="off"
        readOnly={file.readOnly}
        value={text}
        className="field-sizing-fixed min-h-0 flex-1 resize-none font-mono"
        onChange={(event) => setText(event.target.value)}
        onKeyDown={(event) => {
          if ((event.ctrlKey || event.metaKey) && event.key === 's') {
            event.preventDefault();
            submit();
          }
        }}
      />
      <div className="flex min-h-8 items-center gap-2">
        {file.readOnly ? (
          <p className="text-xs text-muted-foreground">
            {m['app.servers.files.read_only']()}
          </p>
        ) : (
          <>
            <div className="min-w-0 flex-1">
              <ErrorText error={write.error} />
            </div>
            <SaveStatus state={save.state} />
            <SaveButton
              type="button"
              state={save.state}
              disabled={!dirty && save.state === 'idle'}
              onClick={submit}
            />
          </>
        )}
      </div>
    </>
  );
}
