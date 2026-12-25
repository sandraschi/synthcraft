# SynthCraft under the hood

This is the detailed description that used to open the main README. The short version is in [README.md](../README.md), the state of each part in [FEATURE_MATRIX.md](FEATURE_MATRIX.md).

**Pure-Rust Modular Synthesizer Studio, Cathedral Pipe Organ Console, 64-Step Acid Sequencer, 8-Voice TR-808/909 Drum Machine, 6-Op FM, Granular & Spectral Engine, Neural DDSP, 16-Band Vocoder, Mastering Bus, CLAP `1.2.2` Plugin (SoundCraft / REAPER), Native VCV Rack 2 Module & DJCraft Stem Forge.**

## Where the sounds come from

SynthCraft is a complete electronic music instrument written in pure Rust (`#![forbid(unsafe_code)]` across the DSP core, the desktop UI and the MCP server). It brings **five decades of synthesizer and organ history** under one roof -- from 1970 Moog ladders, Don Buchla wavefolders, Roland TB-303/TR-808/TR-909, Korg M1, Yamaha DX7, and Baroque cathedral pipe organs to modern 2D physical modeling meshes, 8x Wave Digital Filter circuits, 24-grain live clouds, and multi-core evolutionary Genopatch.

Everything is synthesized. No factory sounds or ROM data are included, see [SAMPLES_AND_M1.md](SAMPLES_AND_M1.md). The history of each sound is in [SYNTH_LINEAGE.md](SYNTH_LINEAGE.md).

The plug-in, plug-in host, C interface and browser crates need some `unsafe` code, because their interfaces are C. See "Unsafe code policy" in [PLUGINS.md](PLUGINS.md).

## One engine, five ways to run it

1. **Standalone Desktop Studio (`synthcraft-app`)** -- 15 workbenches (39 subpages), 129 factory presets (each rendered in a test that checks it is audible and bounded), 5 hardware skins (incl. the high-contrast Daylight Studio), 4 layouts, MIDI In + Out (`midir`), and contextual `? Guide` help on every subpage.
2. **Native CLAP `1.2.2` DAW Plugin (`SynthCraft.clap`)** -- Plugin ID `dev.sandraschi.synthcraft`, embedded hardware UI (`CLAP_EXT_GUI`, Windows only), full MPE & per-note Poly-Mod, bounced in **SoundCraft** and opened in **REAPER** (November 2026).
3. **Native VCV Rack 2 Module (`SynthCraft 2.0.0`) & Live HTTP Bridge** -- Compiled C++/FFI `plugin.dll` (Rack SDK `2.6.6`, live-loaded in VCV Rack Free `2.6.6`) plus live VCV Rack 2 bridge control.
4. **Live DJCraft Bridge (`DJLink` / `DJPD` / `DJFX`)** -- Tempo/Camelot sync, live pad triggers, stereo vocal/deck routing into the 16-Band Vocoder and Granular Cloud, and 1-click `.wav` stem forging.
5. **CLI & Sandboxed MCP `2026-07-28` Server (`synthcraft-mcp`)** -- **74 automation tools** + Antigravity SEP-1865 interactive dashboard (`ui://synthcraft/dashboard.html`).

There is also a WebAssembly build for the browser, see [crates/synthcraft-wasm](../crates/synthcraft-wasm/README.md).

## Handbook and manual

- **Interactive Browser Handbook**: [`docs/site/index.html`](site/index.html), a searchable studio guide covering all **15 workbenches**, **39 subpages**, **129 presets**, **hardware lineage**, and **famous tracks**.
- **Older owner's manual (0.6.0)**: [`synthcraft-manual-v0.6.0.epub`](booklet/synthcraft-manual-v0.6.0.epub), [`synthcraft-owners-manual-v0.6.0.pdf`](booklet/synthcraft-owners-manual-v0.6.0.pdf), [`.designcraft`](booklet/synthcraft-owners-manual-v0.6.0.designcraft). The current one is linked in the README.
