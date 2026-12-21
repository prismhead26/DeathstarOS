import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { flushSync } from 'svelte';
import { SystemStore } from './system.svelte';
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

  it('pauses polling while the window is hidden', async () => {
    const backend = createMockBackend();
    const spy = vi.spyOn(backend, 'getSnapshot');
    const store = new SystemStore(backend);
    const stop = store.start();
    await vi.advanceTimersByTimeAsync(0);
    Object.defineProperty(document, 'hidden', { configurable: true, value: true });
    await vi.advanceTimersByTimeAsync(9000);
    expect(spy).toHaveBeenCalledTimes(1);
    expect(store.status).toBe('paused');
    Object.defineProperty(document, 'hidden', { configurable: true, value: false });
    document.dispatchEvent(new Event('visibilitychange'));
    await vi.advanceTimersByTimeAsync(0);
    expect(spy).toHaveBeenCalledTimes(2);
    expect(store.status).toBe('live');
    stop();
  });
});
