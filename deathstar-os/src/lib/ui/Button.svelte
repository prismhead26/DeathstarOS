<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon, { type IconName } from './Icon.svelte';

  type Variant = 'secondary' | 'ghost' | 'icon';

  let {
    variant = 'secondary',
    icon,
    label,
    pressed,
    disabled = false,
    onclick,
    children,
  }: {
    variant?: Variant;
    icon?: IconName;
    /** Required for icon-only buttons (screen readers, tooltip). */
    label?: string;
    /** Set for toggle buttons (aria-pressed). */
    pressed?: boolean;
    disabled?: boolean;
    onclick: () => void;
    children?: Snippet;
  } = $props();

  const styles: Record<Variant, string> = {
    secondary:
      'h-9 px-3.5 gap-2 rounded-control bg-surface-2 text-fg text-[13px] font-medium enabled:hover:brightness-110 dark:enabled:hover:brightness-125',
    ghost:
      'h-8 px-2.5 gap-1.5 rounded-control text-muted text-[12px] font-medium enabled:hover:bg-surface-2 enabled:hover:text-fg',
    icon: 'size-9 rounded-full bg-surface-2 text-fg enabled:hover:brightness-110 dark:enabled:hover:brightness-125',
  };
</script>

<button
  type="button"
  {disabled}
  {onclick}
  aria-label={label}
  title={label}
  aria-pressed={pressed}
  class="inline-flex shrink-0 items-center justify-center transition duration-150 ease-snappy
         enabled:active:scale-95 disabled:opacity-45 disabled:cursor-not-allowed {styles[variant]}"
>
  {#if icon}<Icon name={icon} size={variant === 'icon' ? 18 : 15} />{/if}
  {#if children}{@render children()}{/if}
</button>
