import { getContext } from 'svelte';
import type { Backend, SettingsPane, Snapshot } from './api/types';
import { debounce } from './util/debounce';
import { HOLD_MS, mergeSnapshot, type Field, type Holds } from './merge';

export type Area = 'sound' | 'connectivity' | 'display' | 'privacy';
export type Status = 'loading' | 'live' | 'paused' | 'offline';

/** Refresh every 3 s while you're looking, 15 s in the background, never while hidden. */
export const POLL_MS = 3000;
export const POLL_IDLE_MS = 15000;
const SLIDER_DEBOUNCE_MS = 80;

const errorText = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** All app state in one place. Components read it and call its actions. */
export class SystemStore {
  snapshot = $state<Snapshot | null>(null);
  status = $state<Status>('loading');
  lastUpdated = $state<Date | null>(null);
  /** Last failed action per area (cleared on the next success there). */
  actionError = $state<Record<Area, string | null>>({
    sound: null,
    connectivity: null,
    display: null,
    privacy: null,
  });

  /** A camera change is waiting on macOS (approval or password prompt). */
  cameraBusy = $state(false);
  /** Just turned the camera back on: apps opened while it was off must be reopened. */
  cameraReturned = $state(false);

  readonly backend: Backend;
  #holds: Holds = {};
  #inFlight: Promise<void> | null = null;
  #now: () => number;

  constructor(backend: Backend, opts: { now?: () => number } = {}) {
    this.backend = backend;
    this.#now = opts.now ?? Date.now;
  }

  /** Reads the Mac. Never runs two reads at once; callers share the one in flight. */
  refresh(): Promise<void> {
    this.#inFlight ??= (async () => {
      try {
        const next = await this.backend.getSnapshot();
        // $state.snapshot: a plain copy (structuredClone can't clone reactive proxies).
        const current = $state.snapshot(this.snapshot);
        const merged = mergeSnapshot(current, next, this.#holds, this.#now());
        // Nothing changed: leave the state alone, so nothing re-renders.
        if (!current || JSON.stringify(merged) !== JSON.stringify(current)) this.snapshot = merged;
        this.lastUpdated = new Date(this.#now());
        if (this.status !== 'paused') this.status = 'live';
      } catch (e) {
        this.status = 'offline';
        console.error('snapshot failed', e);
      } finally {
        this.#inFlight = null;
      }
    })();
    return this.#inFlight;
  }

  /**
   * Starts polling: every POLL_MS while the window has focus, POLL_IDLE_MS
   * when it doesn't, and not at all while it's hidden. Returns a stop function.
   */
  start(): () => void {
    let stopped = false;
    let timer: ReturnType<typeof setTimeout> | undefined;

    const schedule = () => {
      clearTimeout(timer);
      if (stopped) return;
      if (document.hidden) {
        this.status = 'paused';
        return;
      }
      const delay = document.hasFocus() ? POLL_MS : POLL_IDLE_MS;
      timer = setTimeout(() => void this.refresh().then(schedule), delay);
    };
    const wake = () => {
      if (document.hidden) return schedule();
      if (this.status === 'paused') this.status = 'live';
      void this.refresh().then(schedule);
    };

    void this.refresh().then(schedule);
    document.addEventListener('visibilitychange', wake);
    window.addEventListener('focus', wake);
    window.addEventListener('blur', schedule);
    return () => {
      stopped = true;
      clearTimeout(timer);
      document.removeEventListener('visibilitychange', wake);
      window.removeEventListener('focus', wake);
      window.removeEventListener('blur', schedule);
      this.#outputVolume.flush();
      this.#inputVolume.flush();
      this.#brightness.flush();
    };
  }

  #hold(...fields: Field[]) {
    const until = this.#now() + HOLD_MS;
    for (const f of fields) this.#holds[f] = until;
  }

  async #act(area: Area, fields: Field[], fn: () => Promise<void>) {
    this.#hold(...fields);
    try {
      await fn();
      this.actionError[area] = null;
    } catch (e) {
      this.actionError[area] = errorText(e);
      for (const f of fields) delete this.#holds[f];
      await this.refresh(); // show the real state again
    }
  }

  // ---- Sound ----
  #outputVolume = debounce((v: number) => {
    void this.#act('sound', ['outputVolume'], () => this.backend.setOutputVolume(v));
  }, SLIDER_DEBOUNCE_MS);

  setOutputVolume(v: number, final = false) {
    const a = this.snapshot?.audio.value;
    if (!a) return;
    a.output_volume = v;
    this.#hold('outputVolume');
    this.#outputVolume(v);
    if (final) this.#outputVolume.flush();
  }

  setOutputMuted(muted: boolean) {
    const a = this.snapshot?.audio.value;
    if (!a) return Promise.resolve();
    a.output_muted = muted;
    return this.#act('sound', ['outputMuted'], () => this.backend.setOutputMuted(muted));
  }

  #inputVolume = debounce((v: number) => {
    void this.#act('sound', ['inputVolume'], () => this.backend.setInputVolume(v));
  }, SLIDER_DEBOUNCE_MS);

  setInputVolume(v: number, final = false) {
    const a = this.snapshot?.audio.value;
    if (!a) return;
    a.input_volume = v;
    this.#hold('inputVolume');
    this.#inputVolume(v);
    if (final) this.#inputVolume.flush();
  }

  /** Mic mute = input level 0; the backend restores the old level on unmute. */
  async setInputMuted(muted: boolean) {
    const a = this.snapshot?.audio.value;
    if (!a) return;
    // A pending slider value must not win over mute/unmute.
    this.#inputVolume.cancel();
    delete this.#holds.inputVolume;
    if (muted) a.input_volume = 0;
    await this.#act('sound', [], () => this.backend.setInputMuted(muted));
    await this.refresh(); // unmute: show the level the backend restored
  }

  // ---- Connectivity ----
  setWifi(enabled: boolean) {
    if (this.snapshot) this.snapshot.wifi = { value: enabled, error: null };
    return this.#act('connectivity', ['wifi'], () => this.backend.setWifi(enabled));
  }

  setBluetooth(enabled: boolean) {
    const bt = this.snapshot?.bluetooth.value;
    if (bt) bt.enabled = enabled;
    return this.#act('connectivity', ['bluetooth'], () => this.backend.setBluetooth(enabled));
  }

  // ---- Display ----
  #brightness = debounce((v: number) => {
    void this.#act('display', ['brightness'], () => this.backend.setBrightness(v));
  }, SLIDER_DEBOUNCE_MS);

  setBrightness(v: number, final = false) {
    if (!this.snapshot || this.snapshot.brightness.value === null) return;
    this.snapshot.brightness.value = v;
    this.#hold('brightness');
    this.#brightness(v);
    if (final) this.#brightness.flush();
  }

  // ---- Privacy ----
  /**
   * Blocks the camera for every app (macOS asks you to approve it in System
   * Settings), or allows it again (macOS asks for your password).
   */
  async setCameraBlocked(blocked: boolean) {
    const cam = this.snapshot?.camera.value;
    if (cam) {
      if (blocked) cam.pending = true;
      else Object.assign(cam, { policy: 'allowed', pending: false });
    }
    this.cameraBusy = true;
    try {
      await this.#act('privacy', ['camera'], () => this.backend.setCameraBlocked(blocked));
      await this.refresh();
      this.cameraReturned = !blocked && !this.actionError.privacy;
    } finally {
      this.cameraBusy = false;
    }
  }

  openSettings(pane: SettingsPane, area: Area) {
    return this.#act(area, [], () => this.backend.openSettings(pane));
  }
}

const KEY = Symbol('system');
/** Context map for `mount(App, { context })` and component tests. */
export const systemContext = (s: SystemStore) => new Map<unknown, unknown>([[KEY, s]]);
export const useSystem = () => getContext<SystemStore>(KEY);
