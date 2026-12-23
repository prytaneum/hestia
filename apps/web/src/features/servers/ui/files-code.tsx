import { Text } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import type { Server } from '@/api/server';
import { ErrorText } from '@/components/error-text';
import { SaveButton, SaveStatus } from '@/components/save/save-button';
import { useSaveState } from '@/components/save/use-save-state';
import { m } from '@/paraglide/messages.js';

import { createEditorState } from '../model/editor';
import type { Draft } from '../model/file-workspace';
import { encodeText, type TextFile } from '../model/files';
import { useWriteFile } from '../queries/files';
import { useDrafts, workspaceStore } from '../store';

const { setDraft } = workspaceStore.actions;

export function FileCode({
  server,
  path,
  source,
  active,
  autoFocus,
  slot,
}: {
  server: Server;
  path: string;
  source: Draft | TextFile;
  active: boolean;
  autoFocus: boolean;
  slot: HTMLElement | null;
}) {
  const write = useWriteFile(server);
  const save = useSaveState();
  const dirty = useDrafts(server)[path] !== undefined;
  const host = useRef<HTMLDivElement>(null);
  const [initial] = useState(source);
  const [view, setView] = useState<EditorView | null>(null);
  const saved = useRef(
    'saved' in initial ? initial.saved : Text.of(initial.text.split('\n')),
  );
  const { crlf } = initial;
  const readOnly = 'readOnly' in initial && initial.readOnly;

  const track = (state: EditorView['state']) =>
    setDraft(
      server,
      path,
      state.doc.eq(saved.current)
        ? null
        : { state, saved: saved.current, crlf },
    );

  const submit = () => {
    if (!view || !dirty || write.isPending) return;
    const { doc } = view.state;
    void save.run(async () => {
      await write.mutateAsync({ path, text: encodeText(doc.toString(), crlf) });
      saved.current = doc;
      track(view.state);
    });
  };

  const latest = useRef({ submit, track });
  useEffect(() => {
    latest.current = { submit, track };
  });

  useEffect(() => {
    if (!host.current) return;
    const editor = new EditorView({
      parent: host.current,
      state: createEditorState(
        'state' in initial ? initial.state : initial.text,
        {
          path,
          readOnly,
          onSave: () => latest.current.submit(),
          onChange: (state) => latest.current.track(state),
        },
      ),
    });
    setView(editor);
    return () => {
      setView(null);
      editor.destroy();
    };
  }, [initial, path, readOnly]);

  useEffect(() => {
    if (!view || source === initial || 'state' in source) return;
    const { doc } = view.state;
    const next = Text.of(source.text.split('\n'));
    if (!doc.eq(saved.current) || doc.eq(next)) return;
    saved.current = next;
    view.dispatch({ changes: { from: 0, to: doc.length, insert: next } });
  }, [initial, source, view]);

  useEffect(() => {
    if (active && autoFocus) view?.focus();
  }, [active, autoFocus, view]);

  return (
    <>
      <div ref={host} className="min-h-0 flex-1" />
      {readOnly && (
        <p className="shrink-0 border-t border-border px-4 py-2 text-muted-foreground">
          {m['app.servers.files.read_only']()}
        </p>
      )}
      {write.error && (
        <div className="shrink-0 border-t border-border px-4 py-2">
          <ErrorText error={write.error} />
        </div>
      )}
      {active &&
        !readOnly &&
        slot &&
        createPortal(
          <>
            <SaveStatus state={save.state} />
            <SaveButton
              type="button"
              state={save.state}
              disabled={!dirty && save.state === 'idle'}
              onClick={submit}
            />
          </>,
          slot,
        )}
    </>
  );
}
