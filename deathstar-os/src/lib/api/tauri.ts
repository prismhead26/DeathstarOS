import { invoke } from '@tauri-apps/api/core';
import type { Backend } from './types';

export const tauriBackend: Backend = {
  live: true,
  getSnapshot: () => invoke('get_snapshot'),
  setOutputVolume: (volume) => invoke('set_output_volume', { volume }),
  setOutputMuted: (muted) => invoke('set_output_muted', { muted }),
  setInputVolume: (volume) => invoke('set_input_volume', { volume }),
  setInputMuted: (muted) => invoke('set_input_muted', { muted }),
  setWifi: (enabled) => invoke('set_wifi', { enabled }),
  setBluetooth: (enabled) => invoke('set_bluetooth', { enabled }),
  setBrightness: (level) => invoke('set_brightness', { level }),
  setCameraBlocked: (blocked) => invoke('set_camera_blocked', { blocked }),
  openSettings: (pane) => invoke('open_settings', { pane }),
};
