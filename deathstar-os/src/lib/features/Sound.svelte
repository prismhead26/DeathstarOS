<script lang="ts">
  import { useSystem } from '../system.svelte';
  import Card from '../ui/Card.svelte';
  import Slider from '../ui/Slider.svelte';
  import Button from '../ui/Button.svelte';
  import Notice from '../ui/Notice.svelte';

  const sys = useSystem();
  const probe = $derived(sys.snapshot?.audio);
  const a = $derived(probe?.value ?? null);
  const outMuted = $derived(a?.output_muted ?? false);
  const micMuted = $derived(a?.input_volume === 0);
</script>

<Card title="Sound" icon="speaker">
  {#snippet actions()}
    <Button variant="ghost" icon="settings" label="Sound settings" onclick={() => sys.openSettings('sound', 'sound')} />
  {/snippet}

  <Slider
    label={outMuted ? 'Output · muted' : 'Output'}
    value={a?.output_volume ?? null}
    disabled={outMuted}
    oninput={(v) => sys.setOutputVolume(v)}
    onchange={(v) => sys.setOutputVolume(v, true)}
  >
    {#snippet leading()}
      <Button
        variant="icon"
        icon={outMuted ? 'speaker-off' : 'speaker'}
        label={outMuted ? 'Unmute output' : 'Mute output'}
        pressed={outMuted}
        disabled={!a}
        onclick={() => sys.setOutputMuted(!outMuted)}
      />
    {/snippet}
  </Slider>

  <Slider
    label={micMuted ? 'Microphone · muted' : 'Microphone'}
    value={a?.input_volume ?? null}
    oninput={(v) => sys.setInputVolume(v)}
    onchange={(v) => sys.setInputVolume(v, true)}
  >
    {#snippet leading()}
      <Button
        variant="icon"
        icon={micMuted ? 'mic-off' : 'mic'}
        label={micMuted ? 'Unmute microphone' : 'Mute microphone'}
        pressed={micMuted}
        disabled={!a || a.input_volume === null}
        onclick={() => sys.setInputMuted(!micMuted)}
      />
    {/snippet}
  </Slider>

  {#if a && a.output_volume === null}
    <Notice message="This output device doesn't have a volume control." />
  {/if}
  {#if probe?.error}<Notice tone="error" message={probe.error} />{/if}
  {#if sys.actionError.sound}<Notice tone="error" message={sys.actionError.sound} />{/if}
</Card>
