import { useContext, useLayoutEffect, useRef, useState } from 'react';
import { AppDialog, DialogBody } from '@/components/dialog';
import { m } from '@/paraglide/messages.js';
import { PluginMark } from '../../components/mark';
import { joinPage, pageUrl } from '../../document';
import { type Drawn, PluginBundle, Source, SourceIcon } from './types';

const PAGE_HEIGHT = 320;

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

function Page({
  plugin,
  url,
  title,
  height,
}: {
  plugin: string;
  url: string;
  title: string;
  height: number;
}) {
  const frame = useRef<HTMLIFrameElement>(null);
  useLayoutEffect(() => {
    const element = frame.current;
    if (!element) return;
    return joinPage(element, plugin);
  }, [plugin]);
  return (
    <iframe
      ref={frame}
      src={url}
      title={title}
      sandbox="allow-scripts"
      className="block w-full border-0 bg-background"
      style={{ height }}
    />
  );
}

/**
 * The plugin's own page, in an iframe that is boxed in below a bar of host chrome: nothing the page
 * does can paint over the bar, which is why it is a sibling the iframe cannot overflow into.
 */
export function Frame({
  title,
  src,
  height = PAGE_HEIGHT,
  anchor,
}: Drawn<'Frame'>) {
  const source = useContext(Source);
  const icon = useContext(SourceIcon);
  const page = useContext(PluginBundle);
  const url = page.digest ? pageUrl(page.plugin, page.digest, src) : undefined;

  return (
    <section
      {...anchor}
      aria-label={title}
      className="isolate overflow-hidden border border-border"
    >
      <div className="relative z-10 bg-muted px-2 py-1">
        <PluginMark
          name={m['plugin.ui.from']({ plugin: source })}
          icon={icon}
        />
      </div>
      {page.digest && !url && (
        <p role="alert" className="px-2 py-1 text-xs text-destructive">
          {m['plugin.ui.page']({ plugin: source })}
        </p>
      )}
      {url && (
        <Page
          key={url}
          plugin={page.plugin}
          url={url}
          title={title}
          height={height}
        />
      )}
    </section>
  );
}
