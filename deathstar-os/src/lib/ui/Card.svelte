<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon, { type IconName } from './Icon.svelte';

  let {
    title,
    icon,
    actions,
    children,
  }: {
    title: string;
    icon?: IconName;
    actions?: Snippet;
    children: Snippet;
  } = $props();
</script>

<section class="rounded-card bg-surface border border-line shadow-card p-4" aria-label={title}>
  <header class="flex items-center gap-2 mb-3 min-h-7">
    {#if icon}<Icon name={icon} size={16} class="text-muted" />{/if}
    <h2 class="text-[13px] font-semibold uppercase tracking-wide text-muted">{title}</h2>
    {#if actions}<div class="ml-auto flex items-center gap-1">{@render actions()}</div>{/if}
  </header>
  <div class="flex flex-col gap-4">
    {@render children()}
  </div>
</section>
