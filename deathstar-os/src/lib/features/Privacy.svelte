<script lang="ts">
  import { useSystem } from '../system.svelte';
  import Card from '../ui/Card.svelte';
  import Badge from '../ui/Badge.svelte';
  import Button from '../ui/Button.svelte';
  import Icon from '../ui/Icon.svelte';
  import Notice from '../ui/Notice.svelte';
  import Switch from '../ui/Switch.svelte';

  const sys = useSystem();
  const probe = $derived(sys.snapshot?.camera);
  const cam = $derived(probe?.value ?? null);
  const blocked = $derived(cam?.policy === 'blocked');
  const mic = $derived(sys.snapshot?.audio.value?.input_volume ?? null);

  const camStatus = $derived(
    cam === null
      ? 'Unknown'
      : sys.cameraBusy && blocked
        ? 'Waiting for your password…'
        : cam.pending
          ? 'Waiting for approval in System Settings'
          : blocked
            ? 'Off for every app'
            : 'Available to apps',
  );
</script>

<Card title="Privacy" icon="shield">
  <div class="flex items-center gap-3">
    <span
      class="grid size-9 shrink-0 place-items-center rounded-full transition-colors duration-200
             {blocked ? 'bg-danger/15 text-danger' : 'bg-surface-2 text-fg'}"
    >
      <Icon name={blocked ? 'camera-off' : 'camera'} size={18} />
    </span>
    <div class="flex min-w-0 flex-1 flex-col">
      <span class="flex items-center gap-2 text-[14px] text-fg">
        Camera
        {#if cam?.in_use}<Badge tone="warn">In use</Badge>{/if}
      </span>
      <span class="truncate text-[12px] text-muted" aria-live="polite">{camStatus}</span>
    </div>
    <Switch
      label="Camera"
      checked={cam === null ? null : !blocked && !cam.pending}
      busy={sys.cameraBusy}
      tone="success"
      onchange={(allow) => sys.setCameraBlocked(!allow)}
    />
  </div>

  {#if blocked && cam?.in_use}
    <Notice
      tone="error"
      message="An app that already had the camera open keeps it until you quit it (Cmd+Q). New camera use is blocked."
    />
  {/if}

  {#if sys.cameraReturned && !blocked}
    <Notice
      message="Camera is back on, and open apps were told about it. If one still says no camera, switch cameras in its settings or reopen it."
      action={{ label: 'Got it', run: () => (sys.cameraReturned = false) }}
    />
  {/if}

  {#if cam?.pending}
    <Notice
      message="Approve “DeathstarOS: Camera Off” in System Settings → Device Management to finish."
      action={{ label: 'Open', run: () => sys.openSettings('profiles', 'privacy') }}
    />
  {/if}

  <div class="flex items-center gap-3">
    <span class="grid size-9 shrink-0 place-items-center rounded-full bg-surface-2 text-fg">
      <Icon name={mic === 0 ? 'mic-off' : 'mic'} size={18} />
    </span>
    <div class="flex flex-1 flex-col">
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

  <div class="flex flex-wrap gap-2">
    <Button icon="camera" onclick={() => sys.openSettings('camera', 'privacy')}>Camera access</Button>
    <Button icon="mic" onclick={() => sys.openSettings('microphone', 'privacy')}>Mic access</Button>
  </div>

  <p class="text-[11px] leading-snug text-faint">
    Camera off uses Apple's own restriction (a profile you approve once). Turning it back on asks for your Mac
    password.
  </p>

  {#if probe?.error}<Notice tone="error" message={probe.error} />{/if}
  {#if sys.actionError.privacy}<Notice tone="error" message={sys.actionError.privacy} />{/if}
</Card>
