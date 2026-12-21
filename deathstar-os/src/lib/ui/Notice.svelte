<script lang="ts">
  import Icon from './Icon.svelte';

  type Tone = 'info' | 'error';

  let {
    tone = 'info',
    message,
    action,
  }: {
    tone?: Tone;
    message: string;
    action?: { label: string; run: () => void };
  } = $props();
</script>

<div
  role={tone === 'error' ? 'alert' : 'status'}
  class="flex items-start gap-2 rounded-control px-3 py-2 text-[12px] leading-snug
         {tone === 'error' ? 'bg-danger/10 text-danger' : 'bg-surface-2 text-muted'}"
>
  <Icon name="alert" size={14} class="mt-px" />
  <span class="flex-1 select-text">{message}</span>
  {#if action}
    <button
      type="button"
      class="shrink-0 font-semibold underline-offset-2 hover:underline"
      onclick={action.run}>{action.label}</button
    >
  {/if}
</div>
