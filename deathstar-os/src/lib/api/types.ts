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

export interface Camera {
  /** Some app is using a camera right now. */
  in_use: boolean;
  /** 'blocked' = the camera-off restriction is installed: no app can use it. */
  policy: 'allowed' | 'blocked';
  /** The camera-off profile is waiting for approval in System Settings. */
  pending: boolean;
}

export interface Snapshot {
  audio: Probe<VolumeSettings>;
  wifi: Probe<boolean>;
  bluetooth: Probe<Bluetooth>;
  brightness: Probe<number>;
  camera: Probe<Camera>;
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
  | 'wifi'
  | 'profiles';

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
  /** true: hand macOS the camera-off profile to approve. false: remove it (admin prompt). */
  setCameraBlocked(blocked: boolean): Promise<void>;
  openSettings(pane: SettingsPane): Promise<void>;
}
