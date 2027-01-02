export function isMacPlatform(): boolean {
  if (typeof navigator === 'undefined') return false;
  const userAgentData = (
    navigator as Navigator & { userAgentData?: { platform?: string } }
  ).userAgentData;
  const platform = userAgentData?.platform || navigator.platform || navigator.userAgent || '';
  return /mac/i.test(platform);
}

export function isWindowsPlatform(): boolean {
  if (typeof navigator === 'undefined') return false;
  const userAgentData = (
    navigator as Navigator & { userAgentData?: { platform?: string } }
  ).userAgentData;
  const platform = userAgentData?.platform || navigator.platform || navigator.userAgent || '';
  return /win/i.test(platform);
}

export function isLinuxPlatform(): boolean {
  if (typeof navigator === 'undefined') return false;
  const userAgentData = (
    navigator as Navigator & { userAgentData?: { platform?: string } }
  ).userAgentData;
  const platform = userAgentData?.platform || navigator.platform || navigator.userAgent || '';
  return /linux|x11/i.test(platform) && !/android/i.test(platform);
}

// Render keyboard shortcuts with the macOS Command symbol when running on a Mac.
export function formatShortcut(label: string): string {
  if (!isMacPlatform()) return label;
  return label.replace(/Ctrl\s*\+\s*/g, '⌘');
}
