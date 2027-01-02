import { LANGUAGES } from '../utils/languages';
import { LOCALE_OPTIONS } from './types';
import { TranslationDict } from './translations/pt';

export interface NativeMenuLabels {
  aboutApp: string;
  services: string;
  hideApp: string;
  hideOthers: string;
  showAll: string;
  quitApp: string;
  file: string;
  edit: string;
  search: string;
  view: string;
  language: string;
  tools: string;
  window: string;
  help: string;
  newTab: string;
  open: string;
  openRecent: string;
  noRecentDocuments: string;
  clearRecentDocuments: string;
  save: string;
  saveAs: string;
  saveAll: string;
  reloadOriginal: string;
  closeTab: string;
  closeAllTabs: string;
  closeOthers: string;
  quit: string;
  undo: string;
  redo: string;
  cut: string;
  copy: string;
  paste: string;
  selectAll: string;
  duplicateLine: string;
  deleteLine: string;
  moveLineUp: string;
  moveLineDown: string;
  toggleComment: string;
  joinLines: string;
  sortAsc: string;
  sortDesc: string;
  removeDuplicates: string;
  removeEmpty: string;
  trimTrailing: string;
  toUpper: string;
  toLower: string;
  toTitle: string;
  tabsToSpaces: string;
  spacesToTabs: string;
  find: string;
  replace: string;
  findInFiles: string;
  gotoLine: string;
  toggleBookmark: string;
  nextBookmark: string;
  clearBookmarks: string;
  showSidebar: string;
  showToolbar: string;
  showMinimap: string;
  showStatusBar: string;
  splitView: string;
  focusMode: string;
  wordWrap: string;
  showWhitespace: string;
  lineNumbers: string;
  codeFolding: string;
  autocomplete: string;
  highlightActiveLine: string;
  zoomIn: string;
  zoomOut: string;
  zoomReset: string;
  themePrefix: string;
  interfaceLanguage: string;
  encoding: string;
  eolUnix: string;
  eolWindows: string;
  eolMac: string;
  autoDetectLanguage: string;
  formatJson: string;
  minifyJson: string;
  base64Encode: string;
  base64Decode: string;
  urlEncode: string;
  urlDecode: string;
  compareTabs: string;
  ftpPanel: string;
  documentStats: string;
  hashUuid: string;
  exportHtml: string;
  recordMacro: string;
  playMacro: string;
  shortcuts: string;
  downloadDeb: string;
  minimize: string;
  maximize: string;
  bringAllToFront: string;
  languages: Record<string, string>;
  themes: Record<string, string>;
  locales: Record<string, string>;
}

// Translate the complete native shell (menu bar, context menus and Dock menu)
// from the active frontend dictionary so every surface follows the same locale.
export function buildNativeMenuLabels(t: TranslationDict): NativeMenuLabels {
  const themes: Record<string, string> = {};
  for (const id of ['adwaita-dark', 'npp-light', 'monokai', 'nord', 'solarized-light'] as const) {
    themes[id] = t.themes[id];
  }
  const locales: Record<string, string> = {};
  for (const option of LOCALE_OPTIONS) {
    locales[option.id] = option.label;
  }
  const languages: Record<string, string> = {};
  for (const language of LANGUAGES) {
    languages[language.id] =
      language.id === 'plaintext' ? t.languages.plaintext : language.label;
  }

  return {
    aboutApp: t.modals.aboutTitle,
    services: t.native.services,
    hideApp: t.native.hideApp,
    hideOthers: t.native.hideOthers,
    showAll: t.native.showAll,
    quitApp: t.native.quitApp,
    file: t.menu.file,
    edit: t.menu.edit,
    search: t.menu.search,
    view: t.menu.view,
    language: t.menu.language,
    tools: t.menu.tools,
    window: t.native.window,
    help: t.menu.help,
    newTab: t.menu.newTab,
    open: t.menu.openFile,
    openRecent: t.native.openRecent,
    noRecentDocuments: t.native.noRecentDocuments,
    clearRecentDocuments: t.native.clearRecentDocuments,
    save: t.common.save,
    saveAs: t.menu.saveAs,
    saveAll: t.menu.saveAll,
    reloadOriginal: t.menu.reloadOriginal,
    closeTab: t.menu.closeTab,
    closeAllTabs: t.menu.closeAllTabs,
    closeOthers: t.tabs.closeOthers,
    quit: t.native.quit,
    undo: t.menu.undo,
    redo: t.menu.redo,
    cut: t.native.cut,
    copy: t.common.copy,
    paste: t.native.paste,
    selectAll: t.menu.selectAll,
    duplicateLine: t.menu.duplicateLine,
    deleteLine: t.menu.deleteLine,
    moveLineUp: t.menu.moveLineUp,
    moveLineDown: t.menu.moveLineDown,
    toggleComment: t.menu.toggleComment,
    joinLines: t.menu.joinLines,
    sortAsc: t.menu.sortAsc,
    sortDesc: t.menu.sortDesc,
    removeDuplicates: t.menu.removeDuplicates,
    removeEmpty: t.menu.removeEmpty,
    trimTrailing: t.menu.trimTrailing,
    toUpper: t.menu.toUpper,
    toLower: t.menu.toLower,
    toTitle: t.menu.toTitle,
    tabsToSpaces: t.menu.tabsToSpaces,
    spacesToTabs: t.menu.spacesToTabs,
    find: t.menu.find,
    replace: t.menu.replace,
    findInFiles: t.menu.findInAllTabs,
    gotoLine: t.menu.gotoLine,
    toggleBookmark: t.menu.toggleBookmark,
    nextBookmark: t.menu.nextBookmark,
    clearBookmarks: t.menu.clearBookmarks,
    showSidebar: t.menu.sidebar,
    showToolbar: t.menu.toolbar,
    showMinimap: t.menu.minimap,
    showStatusBar: t.menu.statusBar,
    splitView: t.menu.splitView,
    focusMode: t.menu.focusMode,
    wordWrap: t.menu.wordWrap,
    showWhitespace: t.menu.showWhitespace,
    lineNumbers: t.menu.lineNumbers,
    codeFolding: t.menu.codeFolding,
    autocomplete: t.menu.autocomplete,
    highlightActiveLine: t.menu.highlightActiveLine,
    zoomIn: t.menu.zoomIn,
    zoomOut: t.menu.zoomOut,
    zoomReset: t.menu.zoomReset,
    themePrefix: t.menu.themePrefix,
    interfaceLanguage: t.menu.uiLanguage,
    encoding: t.menu.encoding,
    eolUnix: t.status.eolUnix,
    eolWindows: t.status.eolWindows,
    eolMac: t.status.eolMac,
    autoDetectLanguage: t.menu.autoDetectLang,
    formatJson: t.menu.formatJson,
    minifyJson: t.menu.minifyJson,
    base64Encode: t.menu.base64Encode,
    base64Decode: t.menu.base64Decode,
    urlEncode: t.menu.urlEncode,
    urlDecode: t.menu.urlDecode,
    compareTabs: t.menu.diffTabs,
    ftpPanel: t.menu.ftpPanel,
    documentStats: t.menu.stats,
    hashUuid: t.menu.hashUuid,
    exportHtml: t.menu.exportHtml,
    recordMacro: t.menu.recordMacro,
    playMacro: t.menu.playMacro,
    shortcuts: t.menu.shortcuts,
    downloadDeb: t.menu.downloadDeb,
    minimize: t.native.minimize,
    maximize: t.native.maximize,
    bringAllToFront: t.native.bringAllToFront,
    languages,
    themes,
    locales,
  };
}
