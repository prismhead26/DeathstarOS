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
});
