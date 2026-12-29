import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { flushSync } from 'svelte';
import { POLL_IDLE_MS, POLL_MS, SystemStore } from './system.svelte';
import { createMockBackend } from './api/mock';

describe('SystemStore', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('loads a snapshot and goes live', async () => {
    const store = new SystemStore(createMockBackend());
    await store.refresh();
    expect(store.status).toBe('live');
    expect(store.snapshot?.wifi.value).toBe(true);
  });

  it('never runs two snapshot reads at once', async () => {
    const backend = createMockBackend({ latencyMs: 100 });
    const spy = vi.spyOn(backend, 'getSnapshot');
    const store = new SystemStore(backend);
    const a = store.refresh();
    const b = store.refresh();
    expect(a).toBe(b);
    await vi.advanceTimersByTimeAsync(100);
    expect(spy).toHaveBeenCalledOnce();
  });

  it('dragging a slider sends one debounced call, and the final value', async () => {
    const backend = createMockBackend();
    const spy = vi.spyOn(backend, 'setOutputVolume');
    const store = new SystemStore(backend);
    await store.refresh();
    for (const v of [10, 20, 30, 40]) store.setOutputVolume(v);
    expect(store.snapshot!.audio.value!.output_volume).toBe(40); // instant in the UI
    await vi.advanceTimersByTimeAsync(80);
    expect(spy).toHaveBeenCalledTimes(1);
    expect(spy).toHaveBeenLastCalledWith(40);
    store.setOutputVolume(55, true);
    expect(spy).toHaveBeenLastCalledWith(55);
  });

  it('a poll right after a change does not snap the value back', async () => {
    const backend = createMockBackend();
    const store = new SystemStore(backend);
    await store.refresh();
    backend.state.wifi = { value: true, error: null };
    vi.spyOn(backend, 'setWifi').mockImplementation(async () => {}); // the Mac hasn't caught up yet
    await store.setWifi(false);
    await store.refresh();
    expect(store.snapshot!.wifi.value).toBe(false);
    vi.advanceTimersByTime(2000); // hold expires
    await store.refresh();
    expect(store.snapshot!.wifi.value).toBe(true);
  });

  it('a failed action shows its error and restores the real state', async () => {
    const backend = createMockBackend();
    vi.spyOn(backend, 'setBluetooth').mockRejectedValue('Switching Bluetooth needs blueutil');
    const store = new SystemStore(backend);
    await store.refresh();
    await store.setBluetooth(false);
    flushSync();
    expect(store.actionError.connectivity).toBe('Switching Bluetooth needs blueutil');
    expect(store.snapshot!.bluetooth.value!.enabled).toBe(true);
  });

  it('mic mute and unmute restore the previous level', async () => {
    const store = new SystemStore(createMockBackend());
    await store.refresh();
    store.setInputVolume(35, true);
    await vi.advanceTimersByTimeAsync(0);
    await store.setInputMuted(true);
    expect(store.snapshot!.audio.value!.input_volume).toBe(0);
    vi.advanceTimersByTime(2000);
    await store.setInputMuted(false);
    expect(store.snapshot!.audio.value!.input_volume).toBe(35);
  });

  it('goes offline when the backend fails, and recovers', async () => {
    const backend = createMockBackend();
    const spy = vi.spyOn(backend, 'getSnapshot').mockRejectedValueOnce(new Error('boom'));
    vi.spyOn(console, 'error').mockImplementation(() => {});
    const store = new SystemStore(backend);
    await store.refresh();
    expect(store.status).toBe('offline');
    spy.mockRestore();
    await store.refresh();
    expect(store.status).toBe('live');
  });

  it('polls every 3 s with focus, every 15 s without, and not while hidden', async () => {
    const backend = createMockBackend();
    const spy = vi.spyOn(backend, 'getSnapshot');
    const focus = vi.spyOn(document, 'hasFocus').mockReturnValue(true);
    const store = new SystemStore(backend);
    const stop = store.start();
    await vi.advanceTimersByTimeAsync(0);
    expect(spy).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(POLL_MS * 3);
    expect(spy).toHaveBeenCalledTimes(4);

    focus.mockReturnValue(false);
    window.dispatchEvent(new Event('blur'));
    await vi.advanceTimersByTimeAsync(POLL_IDLE_MS - 1);
    expect(spy).toHaveBeenCalledTimes(4);
    await vi.advanceTimersByTimeAsync(1);
    expect(spy).toHaveBeenCalledTimes(5);

    Object.defineProperty(document, 'hidden', { configurable: true, value: true });
    document.dispatchEvent(new Event('visibilitychange'));
    await vi.advanceTimersByTimeAsync(POLL_IDLE_MS * 4);
    expect(spy).toHaveBeenCalledTimes(5);
    expect(store.status).toBe('paused');

    Object.defineProperty(document, 'hidden', { configurable: true, value: false });
    focus.mockReturnValue(true);
    document.dispatchEvent(new Event('visibilitychange'));
    await vi.advanceTimersByTimeAsync(0);
    expect(spy).toHaveBeenCalledTimes(6);
    expect(store.status).toBe('live');
    stop();
  });

  it('an unchanged reading does not replace the state (no re-render)', async () => {
    const store = new SystemStore(createMockBackend());
    await store.refresh();
    const before = store.snapshot;
    await store.refresh();
    expect(store.snapshot).toBe(before);
  });

  it('blocking the camera goes pending, then blocked once approved', async () => {
    const backend = createMockBackend();
    const spy = vi.spyOn(backend, 'setCameraBlocked');
    const store = new SystemStore(backend);
    await store.refresh();
    const done = store.setCameraBlocked(true);
    expect(store.cameraBusy).toBe(true);
    expect(store.snapshot!.camera.value!.pending).toBe(true);
    await done;
    expect(spy).toHaveBeenCalledWith(true);
    expect(store.cameraBusy).toBe(false);
    vi.advanceTimersByTime(2000);
    await store.refresh(); // macOS approved it
    expect(store.snapshot!.camera.value).toMatchObject({ policy: 'blocked', pending: false, in_use: false });

    await store.setCameraBlocked(false);
    expect(spy).toHaveBeenLastCalledWith(false);
    expect(store.snapshot!.camera.value).toMatchObject({ policy: 'allowed', pending: false });
    expect(store.cameraReturned).toBe(true); // reminds you to reopen apps
  });

  it('a cancelled password prompt keeps the camera off and says so', async () => {
    const backend = createMockBackend();
    backend.state.camera = { value: { in_use: false, policy: 'blocked', pending: false }, error: null };
    vi.spyOn(backend, 'setCameraBlocked').mockRejectedValue('Cancelled: the camera is still off.');
    const store = new SystemStore(backend);
    await store.refresh();
    await store.setCameraBlocked(false);
    expect(store.actionError.privacy).toBe('Cancelled: the camera is still off.');
    expect(store.snapshot!.camera.value!.policy).toBe('blocked');
    expect(store.cameraBusy).toBe(false);
    expect(store.cameraReturned).toBe(false);
  });
});
