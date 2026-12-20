import { useEffect, useEffectEvent, useState } from 'react';

import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { bindLabel, keyboardBind, mouseBind } from '../model/key-bind';

export function KeyBindField({
  id,
  value,
  disabled,
  onChange,
}: {
  id: string;
  value: string;
  disabled: boolean;
  onChange: (value: string) => void;
}) {
  const [listening, setListening] = useState(false);

  return (
    <>
      <Button
        id={id}
        variant={listening ? 'default' : 'outline'}
        size="sm"
        className="w-48 truncate font-mono"
        disabled={disabled}
        onClick={() => setListening(true)}
      >
        {listening
          ? m['app.instances.sync.press_key']()
          : (bindLabel(value) ?? m['app.instances.sync.not_bound']())}
      </Button>
      {listening && (
        <BindListener
          onBind={(bind) => {
            setListening(false);
            if (bind && bind !== value) onChange(bind);
          }}
        />
      )}
    </>
  );
}

const SWALLOWED = [
  'pointerdown',
  'mousedown',
  'mouseup',
  'click',
  'auxclick',
  'contextmenu',
] as const;

function BindListener({ onBind }: { onBind: (bind: string | null) => void }) {
  const bind = useEffectEvent(onBind);

  useEffect(() => {
    const listeners = new AbortController();
    const options = { capture: true, signal: listeners.signal };
    const swallow = (event: Event) => {
      event.preventDefault();
      event.stopImmediatePropagation();
    };

    window.addEventListener(
      'keydown',
      (event) => {
        swallow(event);
        bind(keyboardBind(event.code));
      },
      options,
    );
    window.addEventListener(
      'pointerup',
      (event) => {
        swallow(event);
        setTimeout(() => bind(mouseBind(event.button)));
      },
      options,
    );
    window.addEventListener('blur', () => bind(null), options);
    for (const type of SWALLOWED) {
      window.addEventListener(type, swallow, options);
    }
    return () => listeners.abort();
  }, []);

  return null;
}
