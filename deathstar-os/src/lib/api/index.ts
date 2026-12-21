import { isTauri } from '@tauri-apps/api/core';
import { createMockBackend } from './mock';
import { tauriBackend } from './tauri';
import type { Backend } from './types';

/** The real Mac inside the app; a mock in a plain browser (npm run dev). */
export function pickBackend(): Backend {
  return isTauri() ? tauriBackend : createMockBackend({ latencyMs: 120 });
}

export type * from './types';
