# DeathstarOS

A small macOS control center: Wi-Fi, Bluetooth, Focus, sound, mic, brightness, and whether a camera is in use, in one window.

Built with Tauri 2 (Rust), Svelte 5, TypeScript and Tailwind CSS 4.

## What it does

| Control | Reads | Changes | How |
|---|---|---|---|
| Wi-Fi | ✓ | ✓ | `networksetup`, Wi-Fi device found automatically |
| Bluetooth | ✓ | ✓ with [blueutil](https://github.com/toy/blueutil) | `blueutil`, else `system_profiler` (read-only) |
| Focus | ✓ with Full Disk Access | opens Settings | macOS has no public switch for Focus |
| Output volume / mute | ✓ | ✓ | AppleScript `volume settings` |
| Microphone level / mute | ✓ | ✓ | Mute sets input to 0 and restores the old level |
| Brightness | ✓ | ✓ | DisplayServices (built-in display only) |
| Camera in use | ✓ | opens Settings | CoreMediaIO, the same signal as the green dot |

## Run it

Needs macOS 13+, Node 22+, Rust (via rustup), and Xcode Command Line Tools.

```bash
cd deathstar-os
npm ci
npm run app          # dev: the app with hot reload
npm run app:build    # release: src-tauri/target/release/bundle/macos/DeathstarOS.app
```

`npm run dev` runs the UI alone in a browser with a mock Mac ("Preview" badge), which is handy for UI work.

Optional:

- `brew install blueutil` to switch Bluetooth.
- System Settings → Privacy & Security → Full Disk Access → add DeathstarOS, to show whether Focus is on.

No environment variables or secrets are needed (see `.env.example`).

## Check it

```bash
npm run ci   # svelte-check, vitest, vite build, cargo test
```

CI runs the same on GitHub Actions, plus a full macOS app build.

## How it's put together

```
deathstar-os/
  src/                    Svelte UI
    lib/ui/               design system parts (docs/DESIGN-SYSTEM.md)
    lib/features/         Connectivity, Sound, Display, Privacy
    lib/system.svelte.ts  one store: polling, optimistic updates, errors
    lib/api/              Backend interface: tauri.ts (real) and mock.ts
  src-tauri/src/
    commands.rs           Tauri commands (all async)
    run.rs                runs system tools with a timeout
    parse.rs              pure parsers for tool output (unit tested)
    macos.rs              native calls: brightness, camera
```

Why it's fast:

- Every command is `async`, so Tauri runs it off the main thread and the window never freezes. (Sync commands run on the main thread. That, plus a whole-system `lsof` scan, caused the gray window in v0.1.)
- One `get_snapshot` call reads everything in parallel, every 3 s, and skips a tick while the last read is still running. Polling pauses while the window is hidden.
- Each tool call has a 4 s timeout. The slow Bluetooth fallback is cached for 20 s.
- Sliders update the screen right away and send at most one call per 80 ms.

## Security

- No shell plugin and no generic "run a command" API. The UI can only call the app's own commands, and `open_settings` takes a fixed list of panes.
- Strict Content Security Policy. Capabilities are limited to `core:default`.
- Nothing listens on the network.
