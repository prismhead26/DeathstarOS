<script lang="ts">
  import type { Snippet } from 'svelte';

  type Tone = 'neutral' | 'success' | 'warn' | 'danger';

  let { tone = 'neutral', pulse = false, children }: { tone?: Tone; pulse?: boolean; children: Snippet } =
    $props();

  const styles: Record<Tone, string> = {
    neutral: 'bg-surface-2 text-muted',
    success: 'bg-success/15 text-success',
    warn: 'bg-warn/15 text-warn',
    danger: 'bg-danger/15 text-danger',
  };
  const dot: Record<Tone, string> = {
    neutral: 'bg-faint',
    success: 'bg-success',
    warn: 'bg-warn',
    danger: 'bg-danger',
  };
</script>

<span class="inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[12px] font-medium {styles[tone]}">
  <span class="relative flex size-1.5">
    {#if pulse}<span class="absolute inset-0 rounded-full animate-ping opacity-60 {dot[tone]}"></span>{/if}
    <span class="relative size-1.5 rounded-full {dot[tone]}"></span>
  </span>
  {@render children()}
</span>
