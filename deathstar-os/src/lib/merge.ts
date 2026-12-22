import type { Snapshot } from './api/types';

/** Values the user just changed, which a poll must not overwrite yet. */
export type Field = 'outputVolume' | 'outputMuted' | 'inputVolume' | 'wifi' | 'bluetooth' | 'brightness' | 'camera';
export type Holds = Partial<Record<Field, number>>;

/** How long a user change wins over polled values (covers in-flight polls). */
export const HOLD_MS = 1500;

/**
 * Applies a fresh snapshot, but keeps fields the user changed in the last
 * HOLD_MS. Without this a poll that started before a drag snaps the slider back.
 */
export function mergeSnapshot(prev: Snapshot | null, next: Snapshot, holds: Holds, now: number): Snapshot {
  if (!prev) return next;
  const held = (f: Field) => (holds[f] ?? 0) > now;
  const out: Snapshot = structuredClone(next);

  const pa = prev.audio.value;
  const na = out.audio.value;
  if (pa && na) {
    if (held('outputVolume')) na.output_volume = pa.output_volume;
    if (held('outputMuted')) na.output_muted = pa.output_muted;
    if (held('inputVolume')) na.input_volume = pa.input_volume;
  }
  if (held('wifi') && prev.wifi.value !== null) out.wifi = structuredClone(prev.wifi);
  if (held('bluetooth') && prev.bluetooth.value !== null) out.bluetooth = structuredClone(prev.bluetooth);
  if (held('brightness') && prev.brightness.value !== null) out.brightness = structuredClone(prev.brightness);
  if (held('camera') && prev.camera.value !== null) out.camera = structuredClone(prev.camera);
  return out;
}
