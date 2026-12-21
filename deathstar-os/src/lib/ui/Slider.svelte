<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    label,
    value,
    disabled = false,
    color = 'var(--ds-accent)',
    leading,
    oninput,
    onchange,
  }: {
    label: string;
    /** 0–100, or null when unknown. */
    value: number | null;
    disabled?: boolean;
    color?: string;
    leading?: Snippet;
    /** Every move while dragging. */
    oninput: (v: number) => void;
    /** Once, when the drag ends. */
    onchange?: (v: number) => void;
  } = $props();

  const shown = $derived(value === null ? 0 : Math.round(value));
  const read = (e: Event) => Number((e.currentTarget as HTMLInputElement).value);
</script>

<div class="flex items-center gap-3">
  {#if leading}{@render leading()}{/if}
  <div class="flex-1 flex flex-col gap-1.5">
    <div class="flex justify-between text-[13px]">
      <span class="text-fg">{label}</span>
      <span class="tabular-nums text-muted">{value === null ? '—' : `${shown}%`}</span>
    </div>
    <input
      type="range"
      min="0"
      max="100"
      step="1"
      value={shown}
      aria-label={label}
      disabled={disabled || value === null}
      class="ds-range"
      style="--fill: {shown}%; --range-color: {color}"
      oninput={(e) => oninput(read(e))}
      onchange={(e) => onchange?.(read(e))}
    />
  </div>
</div>
