import { useContext, useState } from 'react';
import { AppDialog, DialogBody } from '@/components/dialog';
import { m } from '@/paraglide/messages.js';
import { PluginMark } from '../../components/mark';
import { type Drawn, Source, SourceIcon } from './types';

export function Dialog({
  title,
  open,
  onClose,
  children,
  anchor,
}: Drawn<'Dialog'>) {
  const source = useContext(Source);
  const icon = useContext(SourceIcon);
  const [dismissed, setDismissed] = useState(false);
  if (!open && dismissed) setDismissed(false);
  return (
    <AppDialog
      open={open && !dismissed}
      onOpenChange={(next) => {
        if (next) return;
        setDismissed(true);
        onClose?.({});
      }}
      title={title}
      description={
        <PluginMark
          name={m['plugin.ui.from']({ plugin: source })}
          icon={icon}
        />
      }
    >
      <DialogBody {...anchor}>{children}</DialogBody>
    </AppDialog>
  );
}

export function Frame({ title, anchor }: Drawn<'Frame'>) {
  const source = useContext(Source);
  return (
    <section {...anchor} aria-label={title} className="border border-border">
      <div className="bg-muted px-2 py-1 text-[11px] text-muted-foreground">
        {m['plugin.ui.from']({ plugin: source })}
      </div>
    </section>
  );
}
