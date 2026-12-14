import { open } from '@tauri-apps/plugin-dialog';

export const dialogApi = {
  pickFolder: async (title: string, defaultPath?: string) => {
    const path = await open({ directory: true, title, defaultPath });
    return typeof path === 'string' ? path : null;
  },
};
