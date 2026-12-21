# DeathstarOS design system

Small on purpose: tokens, seven UI parts, and a handful of rules. Everything the app shows is built from these.

## Tokens (`src/app.css`)

Colors are CSS variables that switch with macOS light/dark mode, exposed to Tailwind under semantic names. Components use only the semantic names, never raw colors like `zinc-800`, so a theme change happens in one file.

| Tailwind name | Use |
|---|---|
| `bg` | Window background |
| `surface` / `surface-2` | Cards / controls, hovers and wells on a card |
| `line` | Hairline borders |
| `fg` / `muted` / `faint` | Primary text / secondary text / footnotes |
| `accent` + `on-accent` | "On" state, sliders, focus ring |
| `success` / `warn` / `danger` | Safe / needs attention / failed |
| `focus-mode` | Focus (Do Not Disturb), so it never reads as "on" for something else |
| `sun` | Brightness |
| `track` | Empty part of a slider |

Other tokens: `rounded-card` (18px), `rounded-control` (12px), `shadow-card`, `ease-snappy`, and `font-sans` (SF Pro via the system stack).

## Parts (`src/lib/ui/`)

| Part | What it is | Notes |
|---|---|---|
| `Card` | A titled section | `aria-label` = title, so tests and screen readers find it by role `region` |
| `Tile` | Big square toggle, Control Center style | `role="switch"` + `aria-checked`. `on: null` = unknown. `asSwitch={false}` for tiles that open something |
| `Slider` | Label, value, range | `oninput` fires while dragging, `onchange` once at the end. `value: null` shows "—" and disables |
| `Button` | `secondary`, `ghost`, `icon` | Icon-only buttons need `label` (used for `aria-label` and the tooltip). `pressed` sets `aria-pressed` |
| `Badge` | Status pill with a dot | `tone`: neutral, success, warn, danger. `pulse` for live activity |
| `Notice` | Inline message under a control | `tone="error"` uses `role="alert"`. Optional single `action` |
| `Icon` | 24px stroke icons | Add new icons to the `icons` map. Decorative unless given `label` |

## Rules

1. **Unknown is not off.** When a reading failed or hasn't arrived, show "—" or "Unknown", never a fake "Off".
2. **Instant feedback.** Controls update the screen immediately (optimistic), then the Mac catches up. If the change fails, show the error where it happened and put the real value back.
3. **Errors live next to their control,** in a `Notice`, with the fix when there is one (an install command or an Open Settings button).
4. **Don't pretend.** If macOS doesn't allow a switch (Focus, Bluetooth without blueutil), the tile opens Settings or says read-only.
5. **Accessible by default.** Every control has a name, real roles (`switch`, `region`, `alert`), a visible focus ring, and respects Reduce Motion.
6. **Motion is short** (≤200ms, `ease-snappy`) and only confirms an action.

## Adding a control

1. Add the reading to `Snapshot` in `src-tauri/src/commands.rs`, and mirror it in `src/lib/api/types.ts` and `mock.ts`.
2. Add a setter command and an action in `SystemStore` (`#act(area, fields, fn)` gives optimistic update, hold and error handling).
3. Build the UI from the parts above inside a feature in `src/lib/features/`.
4. Add tests: a parser test in Rust, a store test, and a render test if it has new behavior.
