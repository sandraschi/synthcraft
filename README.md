# SynthCraft

**Pure-Rust Modular Synthesizer Studio, Cathedral Pipe Organ Console, 64-Step Acid Sequencer, 8-Voice TR-808/909 Drum Machine, 6-Op FM, Granular & Spectral Engine, Neural DDSP, 16-Band Vocoder, Mastering Bus, CLAP `1.2.2` Plugin (SoundCraft / REAPER), Native VCV Rack 2 Module & DJCraft Stem Forge.**

![The Genesis of SynthCraft](docs/assets/synthcraft_genesis_comic.jpg)

> **Owner's Manual (Read on iPhone / Tablet / Desktop)**: Download the [**EPUB 3 e-book**](https://github.com/sandraschi/synthcraft/releases/download/v0.6.0/synthcraft-manual-v0.6.0.epub) (Apple Books, Kindle, Kobo, Calibre) or the [**Print-Ready A5 PDF**](https://github.com/sandraschi/synthcraft/releases/download/v0.6.0/synthcraft-owners-manual-v0.6.0.pdf) with inline UI screenshots.
>
> **Interactive Browser Handbook**: Open [`docs/site/index.html`](docs/site/index.html) in any browser for a searchable studio guide covering all **15 workbenches**, **39 subpages**, **129 presets**, **hardware lineage**, and **famous tracks**.
>
> **Thinking of building something similar by hand?** [Read this and sob.](docs/BY_HAND_COST_ESTIMATE.md) *(36,500+ lines of pure Rust, 15 workbenches, CLAP + VCV Rack 2 + WASM + Cathedral Pipe Organ -- the exact 2024 3-engineer, 10--16 month bill.)*

---

## What Is SynthCraft?

SynthCraft is a complete electronic music instrument written in pure Rust (`#![forbid(unsafe_code)]` across the DSP core and desktop UI). It brings **five decades of synthesizer and organ history** under one roof -- from 1970 Moog ladders, Don Buchla wavefolders, Roland TB-303/TR-808/TR-909, Korg M1, Yamaha DX7, and Baroque cathedral pipe organs to modern 2D physical modeling meshes, 8x Wave Digital Filter circuits, 24-grain live clouds, and multi-core evolutionary Genopatch.

One shared DSP engine runs in **five ways**:
1. **Standalone Desktop Studio (`synthcraft-app`)** -- 15 workbenches (39 subpages), 129 audio-verified presets, 5 hardware skins (incl. WCAG AAA Daylight Studio), 4 layouts, MIDI In + Out (`midir`), and contextual `? Guide` help on every subpage.
2. **Native CLAP `1.2.2` DAW Plugin (`SynthCraft.clap`)** -- Plugin ID `dev.sandraschi.synthcraft`, embedded hardware UI (`CLAP_EXT_GUI`), full MPE & per-note Poly-Mod, live-verified in **SoundCraft** and **REAPER**.
3. **Native VCV Rack 2 Module (`SynthCraft 2.0.0`) & Live HTTP Bridge** -- Compiled C++/FFI `plugin.dll` (Rack SDK `2.6.6`, live-loaded in VCV Rack Free `2.6.6`) plus live VCV Rack 2 bridge control.
4. **Live DJCraft Bridge (`DJLink` / `DJPD` / `DJFX`)** -- Tempo/Camelot sync, live pad triggers, stereo vocal/deck routing into the 16-Band Vocoder and Granular Cloud, and 1-click `.wav` stem forging.
5. **CLI & Sandboxed MCP `2026-07-28` Server (`synthcraft-mcp`)** -- **74 automation tools** + Antigravity SEP-1865 interactive dashboard (`ui://synthcraft/dashboard.html`).

---

## Screenshots

| 3U Eurorack & Analog Studio | 64-Step Acid & TR-808/909 Drums |
|---|---|
| ![Eurorack Studio](docs/screenshots/01_eurorack_studio.png) | ![Sequencer & Drums](docs/screenshots/02_sequencer_drums.png) |

| Cathedral Pipe Organ Console | Daylight AAA Next-Gen Lab |
|---|---|
| ![Pipe Organ](docs/screenshots/03_pipe_organ.png) | ![Daylight Next-Gen](docs/screenshots/04_daylight_nextgen.png) |

---

## Documentation Stack (Sub-READMEs)

Instead of cramming everything into one giant page, SynthCraft keeps focused, human-readable sub-READMEs for every aspect of the studio:

| Topic | Sub-README |
|---|---|
| **All 15 Workbenches / 39 Subpages** | [`docs/WORKBENCH_ATLAS.md`](docs/WORKBENCH_ATLAS.md) -> [`docs/workbenches/01..15`](docs/workbenches/) |
| **Interactive HTML Studio Handbook** | [`docs/site/index.html`](docs/site/index.html) |
| **Owner's Manual (EPUB 3 + DesignCraft A5 PDF)** | [`synthcraft-manual-v0.6.0.epub`](docs/booklet/synthcraft-manual-v0.6.0.epub) · [`synthcraft-owners-manual-v0.6.0.pdf`](docs/booklet/synthcraft-owners-manual-v0.6.0.pdf) · [`.designcraft`](docs/booklet/synthcraft-owners-manual-v0.6.0.designcraft) |
| **Complete Feature Matrix & Crate Map** | [`docs/FEATURE_MATRIX.md`](docs/FEATURE_MATRIX.md) |
| **Synth Provenance, History & Famous Tracks** | [`docs/SYNTH_LINEAGE.md`](docs/SYNTH_LINEAGE.md) |
| **CLI & 74 MCP `2026-07-28` Tools** | [`docs/CLI_AND_MCP.md`](docs/CLI_AND_MCP.md) |
| **CLAP `1.2.2`, VCV Rack 2 & WASM Plug-ins** | [`docs/PLUGINS.md`](docs/PLUGINS.md) |
| **Cathedral Pipe Organ & GrandOrgue Bach MIDI** | [`docs/workbenches/15_pipe_organ.md`](docs/workbenches/15_pipe_organ.md) |
| **Sample Banks (WAV/SFZ/SF2) & 1990 PCM** | [`docs/SAMPLES_AND_M1.md`](docs/SAMPLES_AND_M1.md) |
| **Pocket 6-Op FM Hardware Companion** | [`docs/POCKET_FM_SETUP.md`](docs/POCKET_FM_SETUP.md) |
| **Engineering Reassessment (`2026-12-04`)** | [`docs/ANALYSIS_2026-12-04.md`](docs/ANALYSIS_2026-12-04.md) |
| **By-Hand 2024 Cost Estimate** | [`docs/BY_HAND_COST_ESTIMATE.md`](docs/BY_HAND_COST_ESTIMATE.md) |
| **7 Workspace Crate Sub-READMEs** | [`core`](crates/synthcraft-core/README.md) · [`app`](crates/synthcraft-app/README.md) · [`mcp`](crates/synthcraft-mcp/README.md) · [`clap`](crates/synthcraft-clap/README.md) · [`clap-host`](crates/synthcraft-clap-host/README.md) · [`ffi`](crates/synthcraft-ffi/README.md) · [`wasm`](crates/synthcraft-wasm/README.md) |

---

## Quick Start

```powershell
# Launch desktop studio (or run headless smoke test with -Smoke)
.\start.ps1

# Open the interactive HTML documentation handbook
Start-Process docs\site\index.html

# Build & install the native CLAP 1.2.2 DAW plugin
cargo build --release -p synthcraft-clap
just clap-install

# Run CLI or sandboxed 74-tool MCP 2026-07-28 server
cargo run -p synthcraft-mcp -- status --json
cargo run -p synthcraft-mcp -- --automation-read-root D:\AudioIn --automation-write-root D:\AudioOut mcp
```

### Real Sample Banks (CC0)
Sample files are never stored in this repository (`banks/manifest.json` pins source commit, SHA-256, and license). Fetch free CC0 packs to `Documents/SynthCraft/Banks`:

```powershell
synthcraft-mcp list-banks
synthcraft-mcp fetch-bank vsco2ce-cello-section-sus
```

---

## License

Dual-licensed under `MIT OR Apache-2.0`.
