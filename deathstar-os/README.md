# DeathstarOS

A small macOS control center: Wi-Fi, Bluetooth, Focus, sound, mic, brightness, and whether a camera is in use, in one window.

Built with Tauri 2 (Rust), Svelte 5, TypeScript and Tailwind CSS 4.

## What it does

| Control | Reads | Changes | How |
|---|---|---|---|
| Wi-Fi | ✓ | ✓ | `networksetup`, Wi-Fi device found automatically |
| Bluetooth | ✓ | ✓ with [blueutil](https://github.com/toy/blueutil) | `blueutil`, else `system_profiler` (read-only) |
| Focus | ✓ with Full Disk Access | opens Settings | macOS has no public switch for Focus |
| Output volume / mute | ✓ | ✓ | CoreAudio (AppleScript as a fallback) |
| Microphone level / mute | ✓ | ✓ | CoreAudio. Mute sets input to 0 and restores the old level |
| Brightness | ✓ | ✓ | DisplayServices (built-in display only) |
| Camera in use | ✓ | — | CoreMediaIO, the same signal as the green dot |
| Camera off (for every app) | ✓ | ✓ | Apple's `allowCamera = false` restriction profile (see below) |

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

## Camera off

The Camera switch uses the same control Apple, MDM tools and the DISA STIGs use: a configuration profile with `com.apple.applicationaccess` → `allowCamera = false`. While it's installed, no app can use any camera (FaceTime and Photo Booth say no camera is connected).

- **Off:** the app saves `DeathstarOS-Camera-Off.mobileconfig` to `~/Library/Application Support/com.prismhead26.deathstaros/` and hands it to macOS. macOS doesn't let any app install a profile silently, so approve it once in System Settings → General → Device Management (the app opens it for you).
- **On:** the app removes the profile with `profiles remove`, behind the normal macOS password prompt.
- You can also remove "DeathstarOS: Camera Off" yourself in Device Management at any time.
- **On** also restarts macOS's camera services in the same password prompt. They come straight back and announce the camera as connected, so apps that were already open (a browser in a Meet call, Zoom, FaceTime) find it again without being reopened.
- It blocks new camera use. An app that already had the camera open keeps it until you quit it (the app warns you when that happens).
- Tested on macOS 27.2.1. Apple has marked this restriction as deprecated on Macs that aren't managed by an organization, so a future macOS may stop honoring it; the app reads the camera's real state, so it will show if that happens.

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
    commands.rs           Tauri commands (all async), caching
    camera_policy.rs      camera-off profile: build, read, remove
    run.rs                runs system tools with a timeout
    parse.rs              pure parsers for tool output (unit tested)
    macos.rs              native calls: CoreAudio, brightness, camera
```

Why it's light:

- Every command is `async`, so Tauri runs it off the main thread and the window never freezes. (Sync commands run on the main thread. That, plus a whole-system `lsof` scan, caused the gray window in v0.1.)
- Sound, brightness, camera and Focus are read with native calls or a file read: no process is started for them. Wi-Fi and Bluetooth need a tool, so their readings are cached for 10 s (30 s for the system_profiler fallback) and refreshed right after you change them.
- One `get_snapshot` call reads everything in parallel: every 3 s while the window has focus, every 15 s when it doesn't, and not at all while it's hidden. A reading that changed nothing doesn't touch the UI, so nothing redraws.
- No animation runs forever. The window's translucency is drawn by macOS, not by CSS blur.
- Each tool call has a 4 s timeout. Sliders update the screen right away and send at most one call per 80 ms.

## Security

- No shell plugin and no generic "run a command" API. The UI can only call the app's own commands, and `open_settings` takes a fixed list of panes.
- The only admin action is removing the camera profile: a fixed command behind the standard macOS password prompt. The app never sees the password.
- Strict Content Security Policy. Capabilities are limited to `core:default`.
- Nothing listens on the network.
