import { CopyIcon, MinusIcon, SquareIcon, XIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useCallback, useState } from 'react';

import { windowApi } from '@/api/native/window';
import { useSubscription } from '@/hooks/use-subscription';
import { m } from '@/paraglide/messages.js';

export function WindowControls() {
  const [maximized, setMaximized] = useState(false);

  useSubscription(
    useCallback(async () => {
      if (!windowApi.available) return () => {};
      const sync = () =>
        windowApi
          .isMaximized()
          .then(setMaximized)
          .catch(() => {});
      sync();
      return windowApi.onResized(sync);
    }, []),
  );

  const minimize = () => windowApi.available && windowApi.minimize();
  const toggleMaximize = () =>
    windowApi.available && windowApi.toggleMaximize();
  const close = () => windowApi.available && windowApi.close();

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
          ? 'hover:bg-window-close hover:text-window-close-foreground active:bg-window-close/90'
          : 'hover:bg-muted hover:text-foreground active:bg-muted/70',
      )}
    >
      {children}
    </button>
  );
}
