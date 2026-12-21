import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export type Unlisten = () => void;

export interface Transport {
  call<T>(
    domain: string,
    command: string,
    args?: Record<string, unknown>,
  ): Promise<T>;
  listen<T>(event: string, handler: (payload: T) => void): Promise<Unlisten>;
  assetUrl(scheme: string, path: string): string;
}

const tauri: Transport = {
  call: (domain, command, args) => invoke(`plugin:${domain}|${command}`, args),
  listen<T>(event: string, handler: (payload: T) => void) {
    return listen<T>(event, (message) => handler(message.payload));
  },
  assetUrl: (scheme, path) => convertFileSrc(path, scheme),
};

export const client: Transport = tauri;
