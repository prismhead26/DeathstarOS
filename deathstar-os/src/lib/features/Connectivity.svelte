<script lang="ts">
  import { useSystem } from '../system.svelte';
  import Tile from '../ui/Tile.svelte';
  import Notice from '../ui/Notice.svelte';

  const sys = useSystem();
  const s = $derived(sys.snapshot);
  const wifi = $derived(s?.wifi.value ?? null);
  const bt = $derived(s?.bluetooth.value ?? null);
  const focus = $derived(s?.focus.value ?? null);
  const focusNeedsAccess = $derived(!!s?.focus.error?.includes('Full Disk Access'));
</script>

<div class="grid grid-cols-3 gap-3">
  <Tile
    label="Wi-Fi"
    icon="wifi"
    on={wifi}
    status={s?.wifi.error ? 'Unavailable' : undefined}
    disabled={wifi === null}
    onclick={() => sys.setWifi(!wifi)}
  />
  <Tile
    label="Bluetooth"
    icon="bluetooth"
    on={bt?.enabled ?? null}
    status={s?.bluetooth.error ? 'Unavailable' : bt && !bt.can_toggle ? `${bt.enabled ? 'On' : 'Off'} · read-only` : undefined}
    disabled={!bt?.can_toggle}
    onclick={() => sys.setBluetooth(!bt?.enabled)}
  />
  <Tile
    label="Focus"
    icon="moon"
    tone="focus-mode"
    asSwitch={false}
    on={focus}
    status={focus === null ? 'Settings' : focus ? 'On' : 'Off'}
    onclick={() => sys.openSettings('focus', 'connectivity')}
  />
</div>

{#if sys.actionError.connectivity}
  <Notice tone="error" message={sys.actionError.connectivity} />
{/if}
{#if bt && !bt.can_toggle}
  <Notice message="Install blueutil to switch Bluetooth from here: brew install blueutil" />
{/if}
{#if focusNeedsAccess}
  <Notice
    message="Give DeathstarOS Full Disk Access to show whether Focus is on."
    action={{ label: 'Open', run: () => sys.openSettings('full-disk-access', 'connectivity') }}
  />
{/if}
