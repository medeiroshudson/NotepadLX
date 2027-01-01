export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function registerRecentDocument(path: string | undefined): void {
  if (!path || !isTauriRuntime()) return;
  void import('@tauri-apps/api/core')
    .then(({ invoke }) => invoke('register_recent_document', { path }))
    .catch(() => undefined);
}
