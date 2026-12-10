import type { Contribution, Entry } from '@hestia/ui/host';
import { HourglassIcon } from '@phosphor-icons/react';
import { useEffect, useId, useState, useSyncExternalStore } from 'react';
import { Empty } from '@/components/layout/empty';
import { m } from '@/paraglide/messages.js';
import { getLocale } from '@/paraglide/runtime.js';
import { usePlugins } from '@/queries/plugin';
import type { Frame } from '../frame/frame';
import { directionOf } from '../frame/launch';
import { usePool } from '../frame/pool';
import { WorkerNotice } from '../frame/worker-notice';
import { usePluginIcon, useWorkerState } from '../hooks';
import { type Receiver, RemoteRootView } from '../receiver';

function Drawn({
  frame,
  receiver,
  root,
  name,
  icon,
}: {
  frame: Frame;
  receiver: Receiver;
  root: string;
  name: string;
  icon?: string;
}) {
  const worker = useWorkerState(frame.watchdog);
  const locale = getLocale();
  return (
    <>
      <WorkerNotice
        plugin={name}
        phase={worker.phase}
        onRestart={worker.restart}
        onResume={worker.resume}
      />
      {worker.phase !== 'paused' && (
        <RemoteRootView
          receiver={receiver}
          root={root}
          plugin={name}
          icon={icon}
          environment={{ locale, direction: directionOf(locale) }}
        />
      )}
    </>
  );
}

/**
 * One module-drawn view of a plugin: it takes a seat on the plugin's frame, which the pool starts
 * on first show, and draws what the module sends for `id`.
 */
export function PluginRoot({
  plugin,
  kind,
  id,
  entry = null,
}: {
  plugin: string;
  kind: Contribution;
  id: string;
  entry?: Entry | null;
}) {
  const pool = usePool();
  const { list } = usePlugins();
  const info = list?.find((candidate) => candidate.id === plugin);
  const icon = usePluginIcon(info);
  const root = useId();
  const frame = useSyncExternalStore(pool.frames.subscribe, () =>
    pool.frames.get(plugin),
  );
  const [receiver, setReceiver] = useState<Receiver>();
  const [blocked, setBlocked] = useState(false);
  const entryKind = entry?.kind;
  const entryId = entry?.id;

  useEffect(() => {
    setBlocked(pool.frames.show(plugin, root) === null);
    return () => pool.frames.hide(plugin, root);
  }, [pool.frames, plugin, root]);

  useEffect(() => {
    if (!blocked) return;
    return pool.frames.subscribe(() => {
      if (pool.frames.show(plugin, root) !== null) setBlocked(false);
    });
  }, [blocked, pool.frames, plugin, root]);

  useEffect(() => {
    if (!frame) return;
    const found = pool.receiverOf(frame, plugin);
    if (!found) return;
    found.mount(
      root,
      kind,
      id,
      entryKind && entryId ? { kind: entryKind, id: entryId } : null,
    );
    setReceiver(found);
    return () => found.unmount(root);
  }, [pool, frame, plugin, root, kind, id, entryKind, entryId]);

  if (blocked) {
    return <Empty icon={HourglassIcon}>{m['plugin.ui.blocked']()}</Empty>;
  }
  if (!frame || !receiver) return null;
  return (
    <Drawn
      frame={frame}
      receiver={receiver}
      root={root}
      name={info?.name || plugin}
      icon={icon}
    />
  );
}
