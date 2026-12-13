import { CopyIcon, MinusIcon, SquareIcon, XIcon } from '@phosphor-icons/react';
import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { cn } from 'cn';
import { useEffect, useState } from 'react';
import { m } from '@/paraglide/messages.js';

export function WindowControls() {
  const [maximized, setMaximized] = useState(false);
  const inApp = isTauri();

  useEffect(() => {
    if (!inApp) return;
    const win = getCurrentWindow();
    let unlisten: (() => void) | undefined;
    let cancelled = false;

    win
      .isMaximized()
      .then(setMaximized)
      .catch(() => {});
    win
      .onResized(() => {
        win
          .isMaximized()
          .then(setMaximized)
          .catch(() => {});
      })
      .then((fn) => {
        if (cancelled) fn();
        else unlisten = fn;
      });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [inApp]);

  const minimize = () => inApp && getCurrentWindow().minimize();
  const toggleMaximize = () => inApp && getCurrentWindow().toggleMaximize();
  const close = () => inApp && getCurrentWindow().close();

  return (
    <div className="flex h-full">
      <ControlButton label={m['app.window.minimize']()} onClick={minimize}>
        <MinusIcon className="size-4" />
      </ControlButton>
      <ControlButton
        label={
          maximized ? m['app.window.restore']() : m['app.window.maximize']()
        }
        onClick={toggleMaximize}
      >
        {maximized ? (
          <CopyIcon className="size-4 -scale-x-100" />
        ) : (
          <SquareIcon className="size-4" />
        )}
      </ControlButton>
      <ControlButton label={m['app.window.close']()} onClick={close} danger>
        <XIcon className="size-4" />
      </ControlButton>
    </div>
  );
}

function ControlButton({
  label,
  onClick,
  danger,
  children,
}: {
  label: string;
  onClick: () => void;
  danger?: boolean;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      className={cn(
        'flex aspect-square h-full items-center justify-center text-muted-foreground transition-colors outline-none focus-visible:ring-1 focus-visible:ring-inset focus-visible:ring-ring',
        danger
          ? 'hover:bg-[#c42b1c] hover:text-white active:bg-[#c42b1c]/90'
          : 'hover:bg-muted hover:text-foreground active:bg-muted/70',
      )}
    >
      {children}
    </button>
  );
}
