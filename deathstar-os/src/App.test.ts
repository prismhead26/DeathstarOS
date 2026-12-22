import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import App from './App.svelte';
import { SystemStore, systemContext } from './lib/system.svelte';
import { createMockBackend } from './lib/api/mock';

afterEach(cleanup);

function setup() {
  const backend = createMockBackend();
  const store = new SystemStore(backend);
  render(App, { context: systemContext(store) });
  return { backend, store };
}

describe('App', () => {
  it('renders every section once the snapshot arrives', async () => {
    setup();
    expect(await screen.findByRole('switch', { name: /Wi-Fi: On/ })).toBeTruthy();
    expect(screen.getByRole('region', { name: 'Sound' })).toBeTruthy();
    expect(screen.getByRole('region', { name: 'Display' })).toBeTruthy();
    expect(screen.getByRole('region', { name: 'Privacy' })).toBeTruthy();
    expect(screen.getByText('Preview')).toBeTruthy();
  });

  it('switching Wi-Fi updates the tile and the backend', async () => {
    const { backend } = setup();
    const spy = vi.spyOn(backend, 'setWifi');
    const tile = await screen.findByRole('switch', { name: /Wi-Fi/ });
    expect(tile.getAttribute('aria-checked')).toBe('true');
    await fireEvent.click(tile);
    await waitFor(() => expect(tile.getAttribute('aria-checked')).toBe('false'));
    expect(spy).toHaveBeenCalledWith(false);
  });

  it('mute button toggles output mute', async () => {
    const { backend } = setup();
    const btn = await screen.findByRole('button', { name: 'Mute output' });
    await fireEvent.click(btn);
    await screen.findByRole('button', { name: 'Unmute output' });
    expect(backend.state.audio.value!.output_muted).toBe(true);
  });

  it('read-only Bluetooth is disabled with a hint', async () => {
    const { backend } = setup();
    backend.state.bluetooth = { value: { enabled: true, can_toggle: false }, error: null };
    const tile = await screen.findByRole('switch', { name: /Bluetooth/ });
    await fireEvent.click(screen.getByRole('button', { name: 'Refresh now' }));
    await waitFor(() => expect((tile as HTMLButtonElement).disabled).toBe(true));
    expect(screen.getByText(/brew install blueutil/)).toBeTruthy();
  });

  it('the camera switch blocks the camera and shows the approval step', async () => {
    const { backend } = setup();
    const spy = vi.spyOn(backend, 'setCameraBlocked');
    const sw = await screen.findByRole('switch', { name: 'Camera' });
    expect(sw.getAttribute('aria-checked')).toBe('true');
    expect(screen.getByText('Available to apps')).toBeTruthy();
    await fireEvent.click(sw);
    expect(spy).toHaveBeenCalledWith(true);
    expect(await screen.findByText(/Approve “DeathstarOS: Camera Off”/)).toBeTruthy();
    expect(sw.getAttribute('aria-checked')).toBe('false');
  });

  it('shows a blocked camera as off', async () => {
    const { backend } = setup();
    backend.state.camera = { value: { in_use: false, policy: 'blocked', pending: false }, error: null };
    await fireEvent.click(await screen.findByRole('button', { name: 'Refresh now' }));
    expect(await screen.findByText('Off for every app')).toBeTruthy();
    expect(screen.getByRole('switch', { name: 'Camera' }).getAttribute('aria-checked')).toBe('false');
  });

  it('warns when an app kept the camera after it was turned off', async () => {
    const { backend } = setup();
    backend.state.camera = { value: { in_use: true, policy: 'blocked', pending: false }, error: null };
    await fireEvent.click(await screen.findByRole('button', { name: 'Refresh now' }));
    expect(await screen.findByText(/keeps it until you quit it/)).toBeTruthy();
  });
});
