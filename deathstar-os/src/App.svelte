<script lang="ts">
  import { onMount } from 'svelte';
  import { useSystem } from './lib/system.svelte';
  import Connectivity from './lib/features/Connectivity.svelte';
  import Sound from './lib/features/Sound.svelte';
  import Display from './lib/features/Display.svelte';
  import Privacy from './lib/features/Privacy.svelte';
  import Badge from './lib/ui/Badge.svelte';
  import Button from './lib/ui/Button.svelte';
  import Icon from './lib/ui/Icon.svelte';

  const store = useSystem();

  onMount(() => store.start());

  const time = $derived(
    store.lastUpdated?.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit', second: '2-digit' }) ?? '—',
  );
</script>

<main class="mx-auto flex min-h-screen max-w-md flex-col gap-4 px-4 pt-5 pb-4">
  <header class="flex items-center gap-2.5">
    <span class="grid size-9 place-items-center rounded-full bg-fg text-bg">
      <Icon name="logo" size={20} />
    </span>
    <div class="flex flex-col leading-tight">
      <h1 class="text-[17px] font-bold tracking-tight">DeathstarOS</h1>
      <span class="text-[12px] text-muted">Control center</span>
    </div>
    <div class="ml-auto flex items-center gap-1.5">
      {#if !store.backend.live}
        <Badge>Preview</Badge>
      {:else if store.status === 'live'}
        <Badge tone="success">Live</Badge>
      {:else if store.status === 'offline'}
        <Badge tone="danger">Offline</Badge>
      {:else if store.status === 'paused'}
        <Badge>Paused</Badge>
      {/if}
      <Button variant="ghost" icon="refresh" label="Refresh now" onclick={() => store.refresh()} />
    </div>
  </header>

  {#if store.snapshot === null}
    <div class="grid flex-1 place-items-center text-[13px] text-muted" aria-busy="true">
      {store.status === 'offline' ? "Couldn't reach the system. Retrying…" : 'Reading your Mac…'}
    </div>
  {:else}
    <Connectivity />
    <Sound />
    <Display />
    <Privacy />
  {/if}

  <footer class="mt-auto pt-2 text-center text-[11px] text-faint">
    Updated {time} · v{__APP_VERSION__}
  </footer>
</main>
