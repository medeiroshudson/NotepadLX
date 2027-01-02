import { EncodingType, EolType } from '../types/editor';
import { applyEol } from './textTransforms';
import { isTauriRuntime } from './tauriRuntime';

interface FilePickerWritable {
  write: (data: Blob | Uint8Array | string) => Promise<void>;
  close: () => Promise<void>;
}

interface PermissionDescriptorLike {
  mode?: 'read' | 'readwrite';
}

export interface LocalFileHandle {
  readonly name: string;
  readonly kind: 'file';
  readonly path?: string;
  getFile: () => Promise<File>;
  createWritable: () => Promise<FilePickerWritable>;
  queryPermission?: (desc?: PermissionDescriptorLike) => Promise<PermissionState>;
  requestPermission?: (desc?: PermissionDescriptorLike) => Promise<PermissionState>;
}

interface FilePickerWindow extends Window {
  showSaveFilePicker?: (options?: {
    suggestedName?: string;
    excludeAcceptAllOption?: boolean;
  }) => Promise<LocalFileHandle>;
  showOpenFilePicker?: (options?: {
    multiple?: boolean;
    excludeAcceptAllOption?: boolean;
  }) => Promise<LocalFileHandle[]>;
}

export type SavePickerResult =
  | { status: 'saved'; handle: LocalFileHandle; name: string }
  | { status: 'cancelled' }
  | { status: 'unsupported' }
  | { status: 'error'; message: string };

export type OpenPickerResult =
  | { status: 'opened'; entries: Array<{ file: File; handle: LocalFileHandle }> }
  | { status: 'cancelled' }
  | { status: 'unsupported' };

export function buildEncodedBlob(
  content: string,
  eol: EolType,
  encoding: EncodingType
): Blob {
  const formatted = applyEol(content, eol);
  const parts: BlobPart[] =
    encoding === 'UTF-8-BOM'
      ? [new Uint8Array([0xef, 0xbb, 0xbf]), formatted]
      : [formatted];
  return new Blob(parts, { type: 'text/plain;charset=utf-8' });
}

export async function createTauriFileHandle(filePath: string): Promise<LocalFileHandle> {
  const fs = await import('@tauri-apps/plugin-fs');
  let resolvedPath = filePath;
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    const normalized = await invoke<string>('normalize_file_path', { path: filePath });
    if (typeof normalized === 'string' && normalized.length > 0) {
      resolvedPath = normalized;
    }
  } catch {
    // Fall back to the original path when the Tauri bridge is unavailable.
  }
  const name = resolvedPath.split(/[\\/]/).pop() || resolvedPath;

  return {
    name,
    kind: 'file',
    path: resolvedPath,
    getFile: async () => {
      const bytes = await fs.readFile(resolvedPath);
      const copy = new Uint8Array(bytes.byteLength);
      copy.set(bytes);
      return new File([copy.buffer], name, { type: 'text/plain' });
    },
    createWritable: async () => {
      const chunks: Blob[] = [];
      return {
        write: async (data: Blob | Uint8Array | string) => {
          if (data instanceof Blob) {
            chunks.push(data);
          } else if (typeof data === 'string') {
            chunks.push(new Blob([data]));
          } else {
            const copy = new Uint8Array(data.byteLength);
            copy.set(data);
            chunks.push(new Blob([copy.buffer]));
          }
        },
        close: async () => {
          const blob = new Blob(chunks);
          const bytes = new Uint8Array(await blob.arrayBuffer());
          await fs.writeFile(resolvedPath, bytes);
        },
      };
    },
  };
}

export async function writeToFileHandle(
  handle: LocalFileHandle,
  content: string,
  eol: EolType,
  encoding: EncodingType
): Promise<boolean> {
  if (typeof handle.queryPermission === 'function') {
    const current = await handle.queryPermission({ mode: 'readwrite' });
    if (current !== 'granted' && typeof handle.requestPermission === 'function') {
      const requested = await handle.requestPermission({ mode: 'readwrite' });
      if (requested !== 'granted') return false;
    }
  }
  const writable = await handle.createWritable();
  try {
    await writable.write(buildEncodedBlob(content, eol, encoding));
  } finally {
    await writable.close();
  }
  return true;
}

function isPickerBlockedError(err: unknown): boolean {
  if (!(err instanceof DOMException)) return false;
  return err.name === 'SecurityError' || err.name === 'NotAllowedError';
}

async function saveFileWithTauri(
  suggestedName: string,
  content: string,
  eol: EolType,
  encoding: EncodingType
): Promise<SavePickerResult> {
  try {
    const { save } = await import('@tauri-apps/plugin-dialog');
    const filePath = await save({ defaultPath: suggestedName, title: 'Save File' });
    if (!filePath) {
      return { status: 'cancelled' };
    }
    const handle = await createTauriFileHandle(filePath);
    const saved = await writeToFileHandle(handle, content, eol, encoding);
    if (!saved) {
      return { status: 'error', message: 'Permission denied while writing file.' };
    }
    return { status: 'saved', handle, name: handle.name };
  } catch (err) {
    return {
      status: 'error',
      message: err instanceof Error ? err.message : 'Failed to save file.',
    };
  }
}

async function openFilesWithTauri(): Promise<OpenPickerResult> {
  try {
    const { open } = await import('@tauri-apps/plugin-dialog');
    const selected = await open({ multiple: true, title: 'Open Files' });
    if (selected === null) {
      return { status: 'cancelled' };
    }
    const paths = Array.isArray(selected) ? selected : [selected];
    const entries = await Promise.all(
      paths.map(async (filePath) => {
        const handle = await createTauriFileHandle(filePath);
        return { file: await handle.getFile(), handle };
      })
    );
    return { status: 'opened', entries };
  } catch {
    return { status: 'unsupported' };
  }
}

export async function saveFileWithPicker(
  suggestedName: string,
  content: string,
  eol: EolType,
  encoding: EncodingType
): Promise<SavePickerResult> {
  if (isTauriRuntime()) {
    return saveFileWithTauri(suggestedName, content, eol, encoding);
  }

  const win = typeof window !== 'undefined' ? (window as FilePickerWindow) : null;
  if (!win || typeof win.showSaveFilePicker !== 'function') {
    return { status: 'unsupported' };
  }

  try {
    const handle = await win.showSaveFilePicker({ suggestedName });
    const writable = await handle.createWritable();
    try {
      await writable.write(buildEncodedBlob(content, eol, encoding));
    } finally {
      await writable.close();
    }
    return { status: 'saved', handle, name: handle.name };
  } catch (err) {
    if (err instanceof DOMException && err.name === 'AbortError') {
      return { status: 'cancelled' };
    }
    if (isPickerBlockedError(err) || err instanceof TypeError) {
      return { status: 'unsupported' };
    }
    return {
      status: 'error',
      message: err instanceof Error ? err.message : 'Failed to save file.',
    };
  }
}

export async function openFilesWithPicker(): Promise<OpenPickerResult> {
  if (isTauriRuntime()) {
    return openFilesWithTauri();
  }

  const win = typeof window !== 'undefined' ? (window as FilePickerWindow) : null;
  if (!win || typeof win.showOpenFilePicker !== 'function') {
    return { status: 'unsupported' };
  }

  try {
    const handles = await win.showOpenFilePicker({ multiple: true });
    const entries = await Promise.all(
      handles.map(async (handle) => ({
        file: await handle.getFile(),
        handle,
      }))
    );
    return { status: 'opened', entries };
  } catch (err) {
    if (err instanceof DOMException && err.name === 'AbortError') {
      return { status: 'cancelled' };
    }
    if (isPickerBlockedError(err) || err instanceof TypeError) {
      return { status: 'unsupported' };
    }
    return { status: 'unsupported' };
  }
}
