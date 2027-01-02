import { Menu, MenuItem, PredefinedMenuItem } from '@tauri-apps/api/menu';
import type { NativeMenuLabels } from '../i18n/nativeLabels';

export interface EditorContextMenuHandlers {
  onSelectAll: () => void;
  onFind: () => void;
  onReplace: () => void;
  onGotoLine: () => void;
}

export interface AppContextMenuHandlers {
  onNewTab: () => void;
  onOpenFiles: () => void;
  onCloseTab: (tabId: string) => void;
  onCloseOthers: (tabId: string) => void;
}

async function popupAndClose(menu: Menu): Promise<void> {
  try {
    await menu.popup();
  } finally {
    await menu.close();
  }
}

export async function showEditorContextMenu(
  handlers: EditorContextMenuHandlers,
  labels: NativeMenuLabels
): Promise<void> {
  const menu = await Menu.new({
    items: [
      await PredefinedMenuItem.new({ item: 'Cut', text: labels.cut }),
      await PredefinedMenuItem.new({ item: 'Copy', text: labels.copy }),
      await PredefinedMenuItem.new({ item: 'Paste', text: labels.paste }),
      await PredefinedMenuItem.new({ item: 'Separator' }),
      await MenuItem.new({
        id: 'select-all',
        text: labels.selectAll,
        action: () => handlers.onSelectAll(),
      }),
      await PredefinedMenuItem.new({ item: 'Separator' }),
      await MenuItem.new({
        id: 'find',
        text: labels.find,
        action: () => handlers.onFind(),
      }),
      await MenuItem.new({
        id: 'replace',
        text: labels.replace,
        action: () => handlers.onReplace(),
      }),
      await MenuItem.new({
        id: 'goto-line',
        text: labels.gotoLine,
        action: () => handlers.onGotoLine(),
      }),
    ],
  });
  await popupAndClose(menu);
}

export async function showInputContextMenu(labels: NativeMenuLabels): Promise<void> {
  const menu = await Menu.new({
    items: [
      await PredefinedMenuItem.new({ item: 'Cut', text: labels.cut }),
      await PredefinedMenuItem.new({ item: 'Copy', text: labels.copy }),
      await PredefinedMenuItem.new({ item: 'Paste', text: labels.paste }),
      await PredefinedMenuItem.new({ item: 'Separator' }),
      await PredefinedMenuItem.new({ item: 'SelectAll', text: labels.selectAll }),
    ],
  });
  await popupAndClose(menu);
}

export async function showAppContextMenu(
  handlers: AppContextMenuHandlers,
  tabId: string | null | undefined,
  labels: NativeMenuLabels
): Promise<void> {
  const items: Array<MenuItem | PredefinedMenuItem> = [
    await MenuItem.new({
      id: 'app-new-tab',
      text: labels.newTab,
      action: () => handlers.onNewTab(),
    }),
    await MenuItem.new({
      id: 'app-open-files',
      text: labels.open,
      action: () => handlers.onOpenFiles(),
    }),
  ];
  if (tabId) {
    items.push(await PredefinedMenuItem.new({ item: 'Separator' }));
    items.push(
      await MenuItem.new({
        id: 'app-close-tab',
        text: labels.closeTab,
        action: () => handlers.onCloseTab(tabId),
      })
    );
    items.push(
      await MenuItem.new({
        id: 'app-close-others',
        text: labels.closeOthers,
        action: () => handlers.onCloseOthers(tabId),
      })
    );
  }
  const menu = await Menu.new({ items });
  await popupAndClose(menu);
}

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  const editable = target.closest(
    'input, textarea, [contenteditable="true"], [contenteditable=""]'
  );
  if (!editable) return false;
  if (editable instanceof HTMLInputElement) {
    const type = (editable.type || 'text').toLowerCase();
    return ![
      'checkbox',
      'radio',
      'button',
      'submit',
      'reset',
      'range',
      'color',
      'file',
      'hidden',
      'image',
    ].includes(type);
  }
  return true;
}

// Suppresses the generic WKWebView context menu everywhere in the desktop app and
// shows native app menus only where there is a useful action.
export function installGlobalContextMenu(
  handlers: AppContextMenuHandlers,
  labels: NativeMenuLabels
): () => void {
  const onContextMenu = (event: MouseEvent) => {
    if (event.defaultPrevented) return;
    event.preventDefault();
    const target = event.target;
    if (isEditableTarget(target)) {
      void showInputContextMenu(labels).catch(() => undefined);
      return;
    }
    const element = target instanceof Element ? target : null;
    const tabElement = element?.closest<HTMLElement>('[data-context-tab-id]');
    const tabId = tabElement?.dataset.contextTabId ?? null;
    const inAppMenuArea = Boolean(
      element?.closest('[data-app-context-menu], [data-context-tab-id]')
    );
    if (inAppMenuArea) {
      void showAppContextMenu(handlers, tabId, labels).catch(() => undefined);
    }
  };
  document.addEventListener('contextmenu', onContextMenu);
  return () => document.removeEventListener('contextmenu', onContextMenu);
}
