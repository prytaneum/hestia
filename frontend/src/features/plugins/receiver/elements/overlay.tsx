import { useContext, useState } from 'react';
import { AppDialog, DialogBody } from '@/components/dialog';
import { m } from '@/paraglide/messages.js';
import { type Drawn, Source } from './types';

export function Dialog({
  title,
  open,
  onClose,
  children,
  anchor,
}: Drawn<'Dialog'>) {
  const source = useContext(Source);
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
      description={m['plugin.ui.from']({ plugin: source })}
    >
      <DialogBody {...anchor}>{children}</DialogBody>
    </AppDialog>
  );
}

/** The bar naming the plugin is host chrome the plugin cannot cover. */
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
