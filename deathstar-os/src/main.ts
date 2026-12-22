import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { isTauri } from '@tauri-apps/api/core';
import { pickBackend } from './lib/api';
import { SystemStore, systemContext } from './lib/system.svelte';

// Inside the app the window is translucent (see app.css :root.native).
if (isTauri()) document.documentElement.classList.add('native');

const store = new SystemStore(pickBackend());

export default mount(App, {
  target: document.getElementById('app')!,
  context: systemContext(store),
});
