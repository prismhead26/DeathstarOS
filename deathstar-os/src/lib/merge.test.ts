import { describe, expect, it } from 'vitest';
import { mergeSnapshot } from './merge';
import type { Snapshot } from './api/types';

const ok = <T>(value: T) => ({ value, error: null });
const snap = (vol: number, wifi: boolean, bright: number): Snapshot => ({
  audio: ok({ output_volume: vol, input_volume: 50, output_muted: false }),
  wifi: ok(wifi),
  bluetooth: ok({ enabled: true, can_toggle: true }),
  brightness: ok(bright),
  camera: ok({ in_use: false, policy: 'allowed' as const, pending: false }),
  focus: ok(false),
});

describe('mergeSnapshot', () => {
  it('takes the new snapshot when nothing is held', () => {
    const out = mergeSnapshot(snap(10, true, 50), snap(80, false, 20), {}, 1000);
    expect(out.audio.value!.output_volume).toBe(80);
    expect(out.wifi.value).toBe(false);
    expect(out.brightness.value).toBe(20);
  });

  it('keeps held fields and updates the rest', () => {
    const out = mergeSnapshot(snap(10, true, 50), snap(80, false, 20), { outputVolume: 2000, wifi: 2000 }, 1000);
    expect(out.audio.value!.output_volume).toBe(10);
    expect(out.wifi.value).toBe(true);
    expect(out.brightness.value).toBe(20);
  });

  it('expired holds no longer win', () => {
    const out = mergeSnapshot(snap(10, true, 50), snap(80, false, 20), { outputVolume: 999 }, 1000);
    expect(out.audio.value!.output_volume).toBe(80);
  });

  it('first snapshot is taken as-is', () => {
    const next = snap(1, true, 2);
    expect(mergeSnapshot(null, next, { outputVolume: 9e12 }, 0)).toBe(next);
  });

  it('does not mutate its inputs', () => {
    const prev = snap(10, true, 50);
    const next = snap(80, false, 20);
    mergeSnapshot(prev, next, { outputVolume: 2000 }, 1000);
    expect(next.audio.value!.output_volume).toBe(80);
  });
});
