import { useContext, useLayoutEffect, useRef, useState } from 'react';
import { AppDialog, DialogBody } from '@/components/layout/dialog';
import { m } from '@/paraglide/messages.js';
import { PluginMark } from '../../components/mark';
import { pageUrl } from '../../frame/document';
import { holdFrame } from '../../frame/hang';
import {
  type Drawn,
  PluginBundle,
  type PluginBundleValue,
  Source,
  SourceIcon,
} from './types';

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

function Notice({ children }: { children: string }) {
  return (
    <p role="alert" className="px-2 py-1 text-xs text-destructive">
      {children}
    </p>
  );
}

function Page({
  bundle,
  url,
  title,
  height,
  source,
}: {
  bundle: PluginBundleValue;
  url: string;
  title: string;
  height: number;
  source: string;
}) {
  const frame = useRef<HTMLIFrameElement>(null);
  const [refused, setRefused] = useState(false);
  useLayoutEffect(() => {
    const element = frame.current;
    if (!element) return;
    return bundle.join(element, () => setRefused(true));
  }, [bundle]);
  useLayoutEffect(() => holdFrame(bundle.plugin), [bundle.plugin]);
  if (refused)
    return <Notice>{m['plugin.ui.refused']({ plugin: source })}</Notice>;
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
  const bundle = useContext(PluginBundle);
  const { frame, pages } = bundle.served;
  const url = bundle.digest
    ? pageUrl(bundle.plugin, bundle.digest, src)
    : undefined;
  const notice = !bundle.digest
    ? undefined
    : !frame
      ? m['plugin.ui.noframe']({ plugin: source })
      : !url || !pages.includes(src)
        ? m['plugin.ui.page']({ plugin: source })
        : undefined;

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
      {bundle.digest && notice && <Notice>{notice}</Notice>}
      {bundle.digest && url && !notice && (
        <Page
          key={url}
          bundle={bundle}
          url={url}
          title={title}
          height={height}
          source={source}
        />
      )}
    </section>
  );
}
