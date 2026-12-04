# Storytold ArtCraft Beta Submission Checklist -- SynthCraft

Updated: `2026-12-04` (at `v0.5.0` + post-release `main`).

- [x] 3-tier Pure-Rust workspace (`synthcraft-core`, `synthcraft-mcp`, `synthcraft-app`, plus `synthcraft-clap`, `synthcraft-clap-host`, `synthcraft-ffi`, `synthcraft-wasm`)
- [x] `#![forbid(unsafe_code)]` in core/app/mcp/wasm and `clippy::deny(unwrap_used, expect_used, panic, todo, unimplemented)`
- [x] 15 integrated workbenches (39 subpages) in hierarchical `SubApp` sidebar + contextual `? Guide` & searchable `F1` Encyclopedia
- [x] Live audio (`cpal`) and MIDI input (`midir`), WAV/SFZ/SF2 sampler, 129 audio-verified factory presets, Cathedral Pipe Organ Console, and Pocket 6-Op FM companion librarian
- [x] Native CLAP `1.2.2` plugin (`SynthCraft.clap` with `CLAP_EXT_GUI`, MPE/Poly-Mod, cross-platform CI clean, passes `clap-validator` 34/34, live-verified in SoundCraft & REAPER)
- [x] Native VCV Rack 2 module (`SynthCraft 2.0.0`, live-loaded in VCV Rack Free 2.6.6) + live VCV Rack 2 HTTP bridge client & UI
- [x] Live DJCraft bridge (`DJLink`, `DJPD`, `DJFX`) + BPM/Camelot WAV stem exporter
- [x] Bundled SQLite persistence (`rusqlite` 0.41, schema v2, backup before migration, quarantine, background saves)
- [x] 70 MCP `2026-07-28` stdio tools + CLI subcommands + Antigravity SEP-1865 dashboard (`ui://synthcraft/dashboard.html`) + required read/write sandbox
- [x] Headless `egui_kittest` accessibility verification across all 15 workbenches / 39 subpages, 5 skins, 4 layouts, and help tabs
- [x] Route panel edits through `Command` (rule 14)
- [x] Desktop Dark/Light studio screenshots captured (`docs/screenshots/01_eurorack_studio.png` .. `04_daylight_nextgen.png`)
- [x] GitHub Actions CI (`.github/workflows/ci.yml`) + `v0.5.0` GitHub Release with plain EXEs, NSIS installer, `SynthCraft.clap`, and `.mcpb`
