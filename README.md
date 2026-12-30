# SynthCraft

**A synthesizer studio for your desktop, written in pure Rust.** Pick one of 129 sounds and play it, patch your own from modules and cables, build a pattern in the sequencer, or pull the stops of a cathedral pipe organ. When you like it, save it as a `.wav`. No account needed.

**[Download for Windows](https://github.com/sandraschi/synthcraft/releases/download/v0.8.2/synthcraft-0.8.2-setup.exe)** | [First steps](#quick-start) | [What works and what does not yet](#status)

![Rack with nine modules, coloured patch cables between them, preset selector and transport on top](docs/screenshots/01_eurorack_studio.png)

## What Is SynthCraft?

- **Rack:** 13 kinds of modules, cables you drag between jacks, 12 ready-made rigs.
- **Sequencer and drums:** up to 64 steps with accent and slide, live recording, an 8-voice drum machine, MIDI file import and export.
- **Pipe organ:** 16 stops on two manuals and pedal, couplers, swell, wind and tremulant, equal temperament and four historical tunings.
- **Sound engines:** two oscillators and a ladder filter, 6-operator FM, wavetables, granular clouds, 64 partials, plucked strings and vibrating plates by physical modelling, a 16-band vocoder.
- **Samples:** plays WAV, SFZ and SF2, and downloads free CC0 instruments on request.
- **Effects and mastering:** chorus, reverbs, tape, three-band compressor, equalizer, limiter.
- **Hardware:** MIDI keyboards in, external synths out.
- **Help:** every one of the 39 pages has its own guide behind `F1`, with the history of the sound and tracks that made it famous.

The sound engine is one library. The desktop app, a CLAP plug-in, a VCV Rack module, a browser build, a command line and an MCP server for AI assistants all play through it.

### How it started

![The Genesis of SynthCraft](docs/assets/synthcraft_genesis_comic.jpg)

> **Thinking of building something similar by hand?** [Read this and sob.](docs/BY_HAND_COST_ESTIMATE.md) *(36,500+ lines of pure Rust, 15 workbenches, CLAP + VCV Rack 2 + WASM + Cathedral Pipe Organ -- the exact 2024 3-engineer, 10--16 month bill.)*

## Install

**Windows 10 or 11:** download [synthcraft-0.8.2-setup.exe](https://github.com/sandraschi/synthcraft/releases/download/v0.8.2/synthcraft-0.8.2-setup.exe) and run it. It needs no admin rights and adds a Start menu entry and an uninstaller. The file is not signed, so Windows may warn you: choose "More info", then "Run anyway".

The [release page](https://github.com/sandraschi/synthcraft/releases/tag/v0.8.2) also has plain `.exe` files, a portable zip, a Claude Desktop bundle (`.mcpb`) and checksums.

**Linux and macOS:** no download yet. The automatic build compiles and tests SynthCraft on both, but nobody has tried the app there by hand. See [Build from source](#build-from-source).

**As a plug-in in your music software:** the installer contains the app only. Download the Windows plug-in, [SynthCraft.clap](https://github.com/sandraschi/synthcraft/releases/download/v0.8.2/SynthCraft.clap), and copy it to `%LOCALAPPDATA%\Programs\Common\CLAP`. The VCV Rack module has to be built from source. Details: [docs/PLUGINS.md](docs/PLUGINS.md).

> **User Guide & Owner's Manual**: Start with the task-oriented [**User Guide**](docs/guide/index.md), or download the offline [**EPUB 3 e-book**](https://github.com/sandraschi/synthcraft/releases/download/v0.8.0/synthcraft-manual-v0.8.0.epub) (Apple Books, Kindle, Kobo, Calibre) or [**Print-Ready A5 PDF**](https://github.com/sandraschi/synthcraft/releases/download/v0.8.0/synthcraft-manual-v0.8.0.pdf) ([source files](docs/booklet/)).

## Quick Start

1. Turn your speakers down, then start SynthCraft.
2. Press `Space`. The sequencer plays the first sound; press `Space` again to stop.
3. Pick another sound from the **Patch** list at the top, or step through with `<` and `>`.
4. Play it with the computer keys `Z` to `M` and `Q` to `I`, or with a MIDI keyboard.
5. Turn the filter cutoff. `Shift` + drag moves a knob finely, a double-click resets it, `Ctrl+Z` undoes.
6. Save audio in **DJCraft Stem & WAV Forge** as a `.wav`. Your sounds save themselves.

`F1` opens the guide for the page you are on.

## Screenshots

| 3U Eurorack & Analog Studio | 64-Step Acid & TR-808/909 Drums |
|---|---|
| ![Eurorack Studio](docs/screenshots/01_eurorack_studio.png) | ![Sequencer & Drums](docs/screenshots/02_sequencer_drums.png) |

| Cathedral Pipe Organ Console | Daylight AAA Next-Gen Lab |
|---|---|
| ![Pipe Organ](docs/screenshots/03_pipe_organ.png) | ![Daylight Next-Gen](docs/screenshots/04_daylight_nextgen.png) |

## Status

Version 0.8.2, checked on 30 December 2026: all 155 automatic tests pass. They render every preset and check that it sounds and stays within level, and they draw all 39 pages.

| Part | State |
|---|---|
| Desktop app on Windows | Works |
| 129 presets | Work; loudness has not been evened out by ear |
| CLAP plug-in | Works in SoundCraft, opened in REAPER; its own window is Windows only |
| VCV Rack module | Loaded in VCV Rack Free 2.6.6 on Windows; build it yourself |
| Command line and MCP server | Work, 75 tools |
| DAW session export (`.dawproject`) | New in 0.8.2; valid against the official schema, not yet opened in a DAW |
| Claude Desktop bundle (`.mcpb`) | Works since 0.8.1; asks for a folder to read from and one to save to |
| Chat page in the app | Placeholder, not connected to an AI model yet |
| "Neural DDSP" page | Built-in instrument profiles, no trained model yet |
| German | Page names in the sidebar only; everything else is English |
| Linux and macOS | Tested automatically, not by hand |

The full list is in [docs/FEATURE_MATRIX.md](docs/FEATURE_MATRIX.md).

## Command line and AI assistants

`synthcraft-mcp` does the same work without the window:

```powershell
synthcraft-mcp list-patches
synthcraft-mcp render-wav --path loop.wav --duration-ms 2000
```

As an MCP server it only reads and writes in the folders you name, and refuses to start without them. Both folders must exist:

```json
{
  "mcpServers": {
    "synthcraft": {
      "command": "C:\\path\\to\\synthcraft-mcp.exe",
      "args": ["--automation-read-root", "D:\\AudioIn", "--automation-write-root", "D:\\AudioOut", "mcp"]
    }
  }
}
```

### Real Sample Banks (CC0)
Sample files are never stored in this repository (`banks/manifest.json` pins source commit, SHA-256, and license). Fetch free CC0 packs to `Documents/SynthCraft/Banks`:

```powershell
synthcraft-mcp list-banks
synthcraft-mcp fetch-bank vsco2ce-cello-section-sus
```

## Documentation Stack (Sub-READMEs)

The searchable handbook is one file: after cloning, open [`docs/site/index.html`](docs/site/index.html) in a browser.

| Topic | Sub-README |
|---|---|
| **All 15 Workbenches / 39 Subpages** | [`docs/WORKBENCH_ATLAS.md`](docs/WORKBENCH_ATLAS.md) -> [`docs/workbenches/01..15`](docs/workbenches/) |
| **Complete Feature Matrix & Crate Map** | [`docs/FEATURE_MATRIX.md`](docs/FEATURE_MATRIX.md) |
| **What is under the hood, in detail** | [`docs/BACKGROUND.md`](docs/BACKGROUND.md) |
| **Synth Provenance, History & Famous Tracks** | [`docs/SYNTH_LINEAGE.md`](docs/SYNTH_LINEAGE.md) |
| **CLI & 75 MCP `2026-07-28` Tools** | [`docs/CLI_AND_MCP.md`](docs/CLI_AND_MCP.md) |
| **CLAP `1.2.2`, VCV Rack 2 & WASM Plug-ins** | [`docs/PLUGINS.md`](docs/PLUGINS.md) |
| **Cathedral Pipe Organ & GrandOrgue Bach MIDI** | [`docs/workbenches/15_pipe_organ.md`](docs/workbenches/15_pipe_organ.md) |
| **Sample Banks (WAV/SFZ/SF2) & 1990 PCM** | [`docs/SAMPLES_AND_M1.md`](docs/SAMPLES_AND_M1.md) |
| **Pocket 6-Op FM Hardware Companion** | [`docs/POCKET_FM_SETUP.md`](docs/POCKET_FM_SETUP.md) |
| **Engineering Reassessment (`2026-12-04`)** | [`docs/ANALYSIS_2026-12-04.md`](docs/ANALYSIS_2026-12-04.md) |
| **By-Hand 2024 Cost Estimate** | [`docs/BY_HAND_COST_ESTIMATE.md`](docs/BY_HAND_COST_ESTIMATE.md) |
| **7 Workspace Crate Sub-READMEs** | [`core`](crates/synthcraft-core/README.md) · [`app`](crates/synthcraft-app/README.md) · [`mcp`](crates/synthcraft-mcp/README.md) · [`clap`](crates/synthcraft-clap/README.md) · [`clap-host`](crates/synthcraft-clap-host/README.md) · [`ffi`](crates/synthcraft-ffi/README.md) · [`wasm`](crates/synthcraft-wasm/README.md) |

## Craft family

SynthCraft belongs to a family of open desktop apps in Rust built to work with each other and with [ArtCraft](https://getartcraft.com). It plays in **SoundCraft** as a plug-in and sends loops, tempo and key to **DJCraft**.

## Build from source

You need [Rust](https://rustup.rs) (stable). On Linux, install the packages listed in [the automatic build](.github/workflows/ci.yml) first.

```powershell
# Launch desktop studio (or run headless smoke test with -Smoke)
.\start.ps1

# Build & install the native CLAP 1.2.2 DAW plugin
cargo build --release -p synthcraft-clap
just clap-install

# Run CLI or sandboxed 75-tool MCP 2026-07-28 server
cargo run -p synthcraft-mcp -- status --json
cargo run -p synthcraft-mcp -- --automation-read-root D:\AudioIn --automation-write-root D:\AudioOut mcp
```

On Linux and macOS, `cargo run --release -p synthcraft-app` starts the app.

## License

Dual-licensed under `MIT OR Apache-2.0`. Third-party notices are in [ATTRIBUTION.md](ATTRIBUTION.md).

Names of instruments and makers appear in the presets and documents to describe the history of a sound. They belong to their owners, who have no connection with SynthCraft. No factory sounds or ROM data are included.
