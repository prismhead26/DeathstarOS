import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { pickBackend } from './lib/api';
import { SystemStore, systemContext } from './lib/system.svelte';

const store = new SystemStore(pickBackend());

export default mount(App, {
  target: document.getElementById('app')!,
  context: systemContext(store),
});
