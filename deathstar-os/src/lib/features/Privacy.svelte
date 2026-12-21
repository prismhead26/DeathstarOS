<script lang="ts">
  import { useSystem } from '../system.svelte';
  import Card from '../ui/Card.svelte';
  import Badge from '../ui/Badge.svelte';
  import Button from '../ui/Button.svelte';
  import Notice from '../ui/Notice.svelte';

  const sys = useSystem();
  const cam = $derived(sys.snapshot?.camera_in_use);
  const mic = $derived(sys.snapshot?.audio.value?.input_volume ?? null);
</script>

<Card title="Privacy" icon="camera">
  <div class="flex items-center justify-between gap-3">
    <div class="flex flex-col">
      <span class="text-[14px] text-fg">Camera</span>
      <span class="text-[12px] text-muted">Any app using a camera right now</span>
    </div>
    {#if cam?.value === null || cam === undefined}
      <Badge>Unknown</Badge>
    {:else if cam.value}
      <Badge tone="warn" pulse>In use</Badge>
    {:else}
      <Badge tone="success">Not in use</Badge>
    {/if}
  </div>

  <div class="flex items-center justify-between gap-3">
    <div class="flex flex-col">
      <span class="text-[14px] text-fg">Microphone input</span>
      <span class="text-[12px] text-muted">Level 0 means apps hear silence</span>
    </div>
    {#if mic === null}
      <Badge>Unknown</Badge>
    {:else if mic === 0}
      <Badge tone="success">Muted</Badge>
    {:else}
      <Badge tone="warn">Live</Badge>
    {/if}
  </div>

  <div class="flex gap-2">
    <Button icon="camera" onclick={() => sys.openSettings('camera', 'privacy')}>Camera access</Button>
    <Button icon="mic" onclick={() => sys.openSettings('microphone', 'privacy')}>Mic access</Button>
  </div>

  {#if cam?.error}<Notice tone="error" message={cam.error} />{/if}
  {#if sys.actionError.privacy}<Notice tone="error" message={sys.actionError.privacy} />{/if}
</Card>
