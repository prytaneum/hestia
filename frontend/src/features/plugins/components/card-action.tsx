import type { MouseEvent, ReactNode } from 'react';

// A control inside a card-wide link: its own click must not follow the link, and a dialog it
// portals out still bubbles through React to the link, so that click is stopped too.
function stay(event: MouseEvent<HTMLSpanElement>) {
  if (event.currentTarget.contains(event.target as Node))
    event.preventDefault();
  event.stopPropagation();
}

export function CardAction({ children }: { children: ReactNode }) {
  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: only stops the click reaching the card link
    // biome-ignore lint/a11y/useKeyWithClickEvents: the wrapped control handles its own keys
    <span className="flex items-center gap-2" onClick={stay}>
      {children}
    </span>
  );
}
