import { invokeCommand } from './core/ipc';

export function openPath(path: string): Promise<void> {
  return invokeCommand('open_path', { path });
}

export function revealPath(path: string): Promise<void> {
  return invokeCommand('plugin:opener|reveal_item_in_dir', { paths: [path] });
}

export function pendingArchive(): Promise<string | null> {
  return invokeCommand('pending_archive');
}

export function imageToken(): Promise<string> {
  return invokeCommand('image_token');
}

export function openInspector(): Promise<void> {
  return invokeCommand('open_inspector');
}

export function openUrl(url: string): Promise<void> {
  return invokeCommand('open_url', { url });
}
