import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export type Unlisten = () => void;

export interface Transport {
  call<T>(command: string, args?: Record<string, unknown>): Promise<T>;
  listen<T>(event: string, handler: (payload: T) => void): Promise<Unlisten>;
}

const tauri: Transport = {
  call: (command, args) => invoke(command, args),
  listen<T>(event: string, handler: (payload: T) => void) {
    return listen<T>(event, (message) => handler(message.payload));
  },
};

export const client: Transport = tauri;
