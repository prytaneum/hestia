const QUICK_PLAY_SINCE = [1, 20, 0];

export function supportsQuickPlay(gameVersion: string): boolean {
  const parts = gameVersion.trim().split('.');
  if (parts.length < 2) return false;
  const version = parts.map((part) => Number(part));
  if (version.some((part) => !Number.isInteger(part) || part < 0)) return false;
  while (version.length < 3) version.push(0);
  for (let i = 0; i < 3; i++) {
    if (version[i] !== QUICK_PLAY_SINCE[i]) {
      return version[i] > QUICK_PLAY_SINCE[i];
    }
  }
  return true;
}
