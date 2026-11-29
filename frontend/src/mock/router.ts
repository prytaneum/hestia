import { channels } from './channels';
import { commands } from './commands';

function emptyProxy(): unknown {
  return new Proxy([] as unknown[], {
    get(target, prop, receiver) {
      if (prop in target || typeof prop === 'symbol') {
        return Reflect.get(target, prop, receiver);
      }
      return emptyProxy();
    },
  });
}

function hasFixture(channel: string): channel is keyof typeof channels {
  return Object.hasOwn(channels, channel);
}

export function dispatch(cmd: string, args: Record<string, unknown>): unknown {
  if (cmd === 'ipc_call') {
    const channel = String(args.channel);
    const handler = hasFixture(channel) ? channels[channel] : undefined;
    if (handler)
      return handler((args.payload ?? {}) as Record<string, unknown>);
    unlisted(`channel "${channel}"`);
    return emptyProxy();
  }

  const command = commands[cmd];
  if (command) return command(args);
  unlisted(`command "${cmd}"`);
  return null;
}

function unlisted(what: string): void {
  if (import.meta.env.MODE === 'test')
    throw new Error(`[mock] no fixture for ${what}`);
  console.warn(`[mock] no fixture for ${what} — degrading to empty`);
}
