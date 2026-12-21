# DeathstarOS

macOS control-center app: Tauri 2 (Rust) + Svelte 5 + TypeScript + Tailwind 4. All code is in `deathstar-os/`.

- Read `deathstar-os/README.md` (layout, how to run) and `deathstar-os/docs/DESIGN-SYSTEM.md` (UI rules) first.
- Verify with `cd deathstar-os && npm run ci`. The real app only builds and runs on macOS (`npm run app:build`).
- Rust commands must stay `async`: sync Tauri commands run on the main thread and freeze the window (this was the v0.1 gray-window bug).
- System tools go through `run.rs` (timeout, full paths: apps opened from Finder have a minimal PATH). Parsers go in `parse.rs` with tests.
- UI uses only semantic tokens and `src/lib/ui` parts. `Snapshot` in `commands.rs`, `api/types.ts` and `api/mock.ts` must stay in step.
- Personal repo: commit as prismhead26, never with the work email.
