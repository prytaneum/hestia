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

export function frameShown(plugins: string[]): Promise<void> {
  return invokeCommand('frame_shown', { plugins });
}

export function frameVisible(visible: boolean): Promise<void> {
  return invokeCommand('frame_visible', { visible });
}

export function frameBeat(): Promise<void> {
  return invokeCommand('frame_beat');
}

export function hungFrames(): Promise<string[]> {
  return invokeCommand('frame_hung');
}

export function openInspector(): Promise<void> {
  return invokeCommand('open_inspector');
}

export function openUrl(url: string): Promise<void> {
  return invokeCommand('open_url', { url });
}
