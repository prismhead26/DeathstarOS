<script lang="ts">
  import { useSystem } from '../system.svelte';
  import Card from '../ui/Card.svelte';
  import Slider from '../ui/Slider.svelte';
  import Button from '../ui/Button.svelte';
  import Icon from '../ui/Icon.svelte';
  import Notice from '../ui/Notice.svelte';

  const sys = useSystem();
  const probe = $derived(sys.snapshot?.brightness);
</script>

<Card title="Display" icon="sun">
  {#snippet actions()}
    <Button variant="ghost" icon="settings" label="Display settings" onclick={() => sys.openSettings('displays', 'display')} />
  {/snippet}

  <Slider
    label="Brightness"
    value={probe?.value ?? null}
    color="var(--ds-sun)"
    oninput={(v) => sys.setBrightness(v)}
    onchange={(v) => sys.setBrightness(v, true)}
  >
    {#snippet leading()}
      <span class="grid size-9 place-items-center rounded-full bg-surface-2 text-sun">
        <Icon name="sun" size={18} />
      </span>
    {/snippet}
  </Slider>

  {#if probe?.error}
    <Notice message="Brightness works on the built-in display only ({probe.error})." />
  {/if}
  {#if sys.actionError.display}<Notice tone="error" message={sys.actionError.display} />{/if}
</Card>
