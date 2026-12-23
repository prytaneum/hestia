import { useState } from 'react';

import type { ImportSource } from '@/api/instance';
import { QueryState } from '@/components/query-state';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { m } from '@/paraglide/messages.js';

import { useImportSources } from '../queries/imports';
import { ImportPanel } from './import-dialog-panel';

const TRIGGER =
  'h-auto flex-none px-0 py-2.5 after:bg-ember group-data-horizontal/tabs:after:-bottom-px';

export function ImportDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="flex max-h-[85vh] flex-col gap-0 overflow-hidden p-0 sm:max-w-2xl">
        <DialogHeader className="px-5 pt-5 pb-3">
          <DialogTitle>{m['app.instances.import.title']()}</DialogTitle>
          <DialogDescription>
            {m['app.instances.import.description']()}
          </DialogDescription>
        </DialogHeader>
        {open && <ImportSources onDone={() => onOpenChange(false)} />}
      </DialogContent>
    </Dialog>
  );
}

function ImportSources({ onDone }: { onDone: () => void }) {
  const sources = useImportSources();
  const [chosen, setChosen] = useState<string | null>(null);
  const [roots, setRoots] = useState<Record<string, string>>({});

  return (
    <QueryState
      query={sources}
      pending={<Skeleton className="mx-5 mb-5 h-64" />}
    >
      {(list: ImportSource[]) => {
        const source =
          list.find((entry) => entry.id === chosen) ??
          list.find((entry) => entry.root !== null) ??
          list[0];
        if (!source) return null;
        const root = roots[source.id] ?? source.root;
        return (
          <Tabs
            value={source.id}
            onValueChange={(value) => setChosen(value as string)}
            className="flex min-h-0 flex-1 flex-col gap-0"
          >
            <TabsList
              variant="line"
              className="h-auto w-full shrink-0 justify-start gap-6 border-b border-border px-5 py-0"
            >
              {list.map((entry) => (
                <TabsTrigger
                  key={entry.id}
                  value={entry.id}
                  className={TRIGGER}
                >
                  {entry.name ?? m['app.instances.import.folder.tab']()}
                </TabsTrigger>
              ))}
            </TabsList>
            <ImportPanel
              key={`${source.id}:${root ?? ''}`}
              source={source}
              root={root}
              onRoot={(next) =>
                setRoots((current) => ({ ...current, [source.id]: next }))
              }
              onDone={onDone}
            />
          </Tabs>
        );
      }}
    </QueryState>
  );
}
