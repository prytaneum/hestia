interface Incoming {
  data: unknown;
  source: unknown;
  ports: readonly MessagePort[];
}

export interface Embedded {
  parent: unknown;
  addEventListener(type: 'message', listener: (event: Incoming) => void): void;
  removeEventListener(
    type: 'message',
    listener: (event: Incoming) => void,
  ): void;
}

/** Hands over the port of the first `init` the embedding window sends; any other sender is ignored. */
export function onInit(window: Embedded, join: (port: MessagePort) => void) {
  const init = (event: Incoming) => {
    const { type } = (event.data ?? {}) as { type?: unknown };
    const [port] = event.ports;
    if (event.source !== window.parent || type !== 'init' || !port) return;
    window.removeEventListener('message', init);
    join(port);
  };
  window.addEventListener('message', init);
}
