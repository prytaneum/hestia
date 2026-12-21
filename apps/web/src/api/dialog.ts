import { open, save } from '@tauri-apps/plugin-dialog';

export interface FileFilter {
  name: string;
  extensions: string[];
}

export const dialogApi = {
  pickFolder: async (title: string, defaultPath?: string) => {
    const path = await open({ directory: true, title, defaultPath });
    return typeof path === 'string' ? path : null;
  },
  pickFiles: async (title: string, filters: FileFilter[]) => {
    const paths = await open({ multiple: true, title, filters });
    return paths ?? [];
  },
  pickFile: async (title: string, filters: FileFilter[]) => {
    const path = await open({ title, filters });
    return typeof path === 'string' ? path : null;
  },
  saveFile: async (title: string, defaultPath: string, filters: FileFilter[]) =>
    (await save({ title, defaultPath, filters })) ?? null,
};
