// Mirrors src-tauri/src/commands.rs. Keep the two in step.

export interface Probe<T> {
  value: T | null;
  error: string | null;
}

export interface VolumeSettings {
  /** null when the output device has no volume control (e.g. HDMI). */
  output_volume: number | null;
  input_volume: number | null;
  output_muted: boolean;
}

export interface Bluetooth {
  enabled: boolean;
  /** false without blueutil installed. */
  can_toggle: boolean;
}

export interface Snapshot {
  audio: Probe<VolumeSettings>;
  wifi: Probe<boolean>;
  bluetooth: Probe<Bluetooth>;
  brightness: Probe<number>;
  camera_in_use: Probe<boolean>;
  focus: Probe<boolean>;
}

export type SettingsPane =
  | 'camera'
  | 'microphone'
  | 'full-disk-access'
  | 'focus'
  | 'sound'
  | 'displays'
  | 'bluetooth'
  | 'wifi';

export interface Backend {
  /** True when talking to the real Mac, false for the preview/mock. */
  readonly live: boolean;
  getSnapshot(): Promise<Snapshot>;
  setOutputVolume(volume: number): Promise<void>;
  setOutputMuted(muted: boolean): Promise<void>;
  setInputVolume(volume: number): Promise<void>;
  setInputMuted(muted: boolean): Promise<void>;
  setWifi(enabled: boolean): Promise<void>;
  setBluetooth(enabled: boolean): Promise<void>;
  setBrightness(level: number): Promise<void>;
  openSettings(pane: SettingsPane): Promise<void>;
}
