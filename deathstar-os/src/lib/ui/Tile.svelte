<script lang="ts">
  import Icon, { type IconName } from './Icon.svelte';

  type Tone = 'accent' | 'focus-mode';

  let {
    label,
    icon,
    on,
    status,
    disabled = false,
    tone = 'accent',
    asSwitch = true,
    onclick,
  }: {
    label: string;
    icon: IconName;
    /** null = unknown (still loading or unreadable). */
    on: boolean | null;
    status?: string;
    disabled?: boolean;
    tone?: Tone;
    /** False for tiles that open something instead of switching. */
    asSwitch?: boolean;
    onclick: () => void;
  } = $props();

  const toneBg: Record<Tone, string> = {
    accent: 'bg-accent text-on-accent shadow-[0_4px_14px_-4px_var(--ds-accent)]',
    'focus-mode': 'bg-focus-mode text-on-accent shadow-[0_4px_14px_-4px_var(--ds-focus-mode)]',
  };
  const subtitle = $derived(status ?? (on === null ? '—' : on ? 'On' : 'Off'));
</script>

<button
  type="button"
  role={asSwitch ? 'switch' : undefined}
  aria-checked={asSwitch ? on === true : undefined}
  aria-label="{label}: {subtitle}"
  {disabled}
  {onclick}
  class="group flex flex-col items-start gap-3 rounded-card border border-line bg-surface p-3.5 text-left
         shadow-card transition-[transform,background-color] duration-150 ease-snappy
         enabled:hover:-translate-y-px enabled:active:scale-[0.97]
         disabled:opacity-55 disabled:cursor-not-allowed"
>
  <span
    class="grid size-9 place-items-center rounded-full transition-colors duration-200
           {on ? toneBg[tone] : 'bg-surface-2 text-muted'}"
  >
    <Icon name={icon} size={19} />
  </span>
  <span class="flex flex-col leading-tight">
    <span class="text-[14px] font-semibold text-fg">{label}</span>
    <span class="text-[12px] text-muted">{subtitle}</span>
  </span>
</button>
