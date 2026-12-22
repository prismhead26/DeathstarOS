<script lang="ts">
  import type { Snippet } from 'svelte';

  type Tone = 'neutral' | 'success' | 'warn' | 'danger';

  let { tone = 'neutral', children }: { tone?: Tone; children: Snippet } = $props();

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
  <span class="size-1.5 rounded-full {dot[tone]}"></span>
  {@render children()}
</span>
