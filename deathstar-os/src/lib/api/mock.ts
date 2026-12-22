import type { Backend, Snapshot } from './types';

const ok = <T>(value: T) => ({ value, error: null });

/**
 * In-memory Mac for `npm run dev` in a browser and for tests. Behaves like the
 * real backend (mic mute restores its level, Focus is read-only, etc.).
 */
export function createMockBackend(opts: { latencyMs?: number } = {}): Backend & {
  state: Snapshot;
} {
  const latency = opts.latencyMs ?? 0;
  const wait = () => (latency > 0 ? new Promise((r) => setTimeout(r, latency)) : Promise.resolve());
  let micRestore = 60;

  const state: Snapshot = {
    audio: ok({ output_volume: 45, input_volume: 60, output_muted: false }),
    wifi: ok(true),
    bluetooth: ok({ enabled: true, can_toggle: true }),
    brightness: ok(70),
    camera: ok({ in_use: false, policy: 'allowed', pending: false }),
    focus: ok(false),
  };
  const audio = () => state.audio.value!;

  return {
    live: false,
    state,
    async getSnapshot() {
      await wait();
      const snap = structuredClone(state);
      const cam = state.camera.value;
      if (cam?.pending) state.camera = ok({ in_use: false, policy: 'blocked', pending: false });
      return snap;
    },
    async setOutputVolume(v) {
      await wait();
      audio().output_volume = v;
    },
    async setOutputMuted(m) {
      await wait();
      audio().output_muted = m;
    },
    async setInputVolume(v) {
      await wait();
      audio().input_volume = v;
    },
    async setInputMuted(m) {
      await wait();
      if (m) {
        if ((audio().input_volume ?? 0) > 0) micRestore = audio().input_volume!;
        audio().input_volume = 0;
      } else {
        audio().input_volume = micRestore;
      }
    },
    async setWifi(e) {
      await wait();
      state.wifi = ok(e);
    },
    async setBluetooth(e) {
      await wait();
      state.bluetooth = ok({ enabled: e, can_toggle: true });
    },
    async setBrightness(l) {
      await wait();
      state.brightness = ok(l);
    },
    async setCameraBlocked(blocked) {
      await wait();
      // Like macOS: blocking waits for approval (approved on the next read here);
      // allowing removes the restriction right away.
      state.camera = ok(
        blocked
          ? { in_use: false, policy: 'allowed', pending: true }
          : { in_use: false, policy: 'allowed', pending: false },
      );
    },
    async openSettings() {
      await wait();
    },
  };
}
