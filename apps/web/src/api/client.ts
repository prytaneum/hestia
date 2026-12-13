import { invoke } from '@tauri-apps/api/core';

export interface Transport {
  call<T>(command: string, args?: Record<string, unknown>): Promise<T>;
}

const tauri: Transport = {
  call: (command, args) => invoke(command, args),
};

export const client: Transport = tauri;
