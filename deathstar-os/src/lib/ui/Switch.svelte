<script lang="ts">
  let {
    label,
    checked,
    disabled = false,
    busy = false,
    tone = 'accent',
    onchange,
  }: {
    /** Accessible name (the visible label lives next to it). */
    label: string;
    /** null = unknown. */
    checked: boolean | null;
    disabled?: boolean;
    /** Waiting on the system (approval or password): dims the thumb, ignores clicks. */
    busy?: boolean;
    tone?: 'accent' | 'success';
    onchange: (checked: boolean) => void;
  } = $props();

  const on = $derived(checked === true);
  const track = $derived(on ? (tone === 'success' ? 'bg-success' : 'bg-accent') : 'bg-track');
</script>

<button
  type="button"
  role="switch"
  aria-checked={on}
  aria-label={label}
  aria-busy={busy || undefined}
  disabled={disabled || checked === null || busy}
  onclick={() => onchange(!on)}
  class="relative inline-flex h-[26px] w-[44px] shrink-0 items-center rounded-full p-[3px]
         transition-colors duration-200 ease-snappy {track}
         disabled:cursor-not-allowed {busy ? 'cursor-progress' : 'disabled:opacity-50'}"
>
  <span
    class="size-5 rounded-full bg-white shadow-[0_1px_3px_rgb(0_0_0/0.3)] transition-transform duration-200 ease-snappy
           {on ? 'translate-x-[18px]' : 'translate-x-0'} {busy ? 'opacity-70' : ''}"
  ></span>
</button>
