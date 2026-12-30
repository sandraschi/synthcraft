# SynthCraft -- Complete Feature Matrix (`v0.8.2`)

Capabilities marked `Implemented` are verified by automated tests (`cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `[craft-floor] ok synthcraft`).

| Capability | Status | Crate / Module |
|---|---|---|
| Dual VCO (`10` waveforms incl. morphing `Wavetable`, FM/detune) + 4-Pole ZDF Resonant Ladder VCF (`4` modes) | `Implemented` | `synthcraft-core::{model, dsp, wavetable}` |
| Live Analog Calibration (`VintageSlopParams` per-voice tolerance/thermal drift + ZDF bass-preserving resonance compensation) | `Implemented` | `synthcraft-core::{analog_simd, rt}`, `synthcraft-app::mod_wavetable_ui` |
| Multi-row 3U Eurorack skiff (`13` modules, draggable DSP-wired cables, `12` pre-patched Rack Rigs) | `Implemented` | `synthcraft-core::{rack, rack_presets}`, `synthcraft-app::rack_canvas` |
| 3U CLAP `1.2.2` Host module (loads external `.clap` plugins with live `CLAP_EVENT_PARAM_MOD` CV modulation) | `Implemented` | `synthcraft-clap-host`, `synthcraft-core::clap_host` |
| 129-Preset Audio-Verified Factory Bank (12 categories incl. 10 Cathedral Pipe Organs) & Serum/Pigments Pro Preset Browser | `Implemented` | `synthcraft-core::preset_bank`, `synthcraft-app::preset_browser_ui` |
| Drag-and-Drop Modulation Bar, Visual 16-Harmonic Wavetable Frame Editor & OS `.wav` Drag-and-Drop (Granular/IR/Genopatch) | `Implemented` | `synthcraft-app::mod_wavetable_ui`, `synthcraft-core::{granular, fx_rack}` |
| General Modulation Matrix (`8` bipolar routes), Real-Time Arpeggiator & Scala `.scl` Microtonal Tuning | `Implemented` | `synthcraft-core::{mod_matrix, arp, tuning}` |
| ADSR Envelope + Tempo-Synced LFO + 64-Step (4-Bar) Acid Sequencer (Live Record + SMF `.mid` import/export) | `Implemented` | `synthcraft-core::{model, smf_import}`, `synthcraft-app::live` |
| 8-Voice Pure-Rust TR-808/909 Analog & FM Drum Machine (64 steps, Hi-Hat choke, swing, Euclidean fills, 6 kits) | `Implemented` | `synthcraft-core::drums`, `synthcraft-app::drums_ui` |
| Drawable 16-Point MSEG Envelopes + Dual Morphing Filter B (Formant A-E-I-O-U, Comb +/-, MS-20) + Animated Knob Mod Rings | `Implemented` | `synthcraft-core::nextgen`, `synthcraft-app::{controls, nextgen_ui}` |
| 24-Grain Live-Capture Granular Cloud + 64-Partial Spectral Additive Resynthesis | `Implemented` | `synthcraft-core::granular`, `synthcraft-app::nextgen_ui` |
| Multi-Core Evolutionary Genopatch Audio-to-Patch Matcher (`std::thread::scope`) | `Implemented` | `synthcraft-core::genopatch`, `synthcraft-app::nextgen_ui` |
| 6-Operator Thru-Zero FM Matrix (6x6) + 16-Voice Hyper-Unison Stack | `Implemented` | `synthcraft-core::fm_unison`, `synthcraft-app::pro_lab_ui` |
| Reorderable Studio FX Rack (OTT 3-Band, Convolution IR Reverb, Shimmer Reverb, Analog Tape & Bitcrusher) | `Implemented` | `synthcraft-core::fx_rack`, `synthcraft-app::pro_lab_ui` |
| Goliath 8x8 2D FDTD Physical Modeling Mesh + 8x Oversampled WDF Circuits (Moog CP3, Buchla 292 LPG, TB-303) | `Implemented` | `synthcraft-core::physical`, `synthcraft-app::pro_lab_ui` |
| Full MPE & CLAP 1.2.2 Poly-Mod + 3D Waterfall Spectrogram + Lissajous Vectorscope + Neural DDSP Timbre Transfer | `Implemented` | `synthcraft-core::{rt, neural_ddsp}`, `synthcraft-clap`, `synthcraft-app::visualizers_ui` |
| 1-Finger Chord Memory / Scale Lock + 16-Band Analog Vocoder + 8-Scene XY Morph + Studio Mastering Chain | `Implemented` | `synthcraft-core::{chord_mem, vocoder, scenes, mastering}`, `synthcraft-app::perf_master_ui` |
| 16-Stop Cathedral Pipe Organ Console (3 divisions, 8 pistons, couplers, Swell/Crescendo, chiff, wind sag, 5 temperaments) + GrandOrgue Bach MIDI Depot | `Implemented` | `synthcraft-core::pipe_organ`, `synthcraft-app::pipe_organ_ui` |
| Pocket 6-Op FM Hardware Companion Librarian (CC map, SysEx dump inspect, sample plan, bank validation & SFZ export) | `Implemented` | `synthcraft-core::pocket_6op`, `docs/POCKET_FM_SETUP.md` |
| Live VCV Rack 2 HTTP Bridge Client, Workbench 1 UI & 6 MCP Tools | `Implemented` | `synthcraft-core::vcv_bridge`, `synthcraft-app::vcv_bridge_ui` |
| DAW session export (`.dawproject`: tempo, synth and drum note tracks, stereo render) | `Implemented; schema-valid, not yet opened in a DAW` | `synthcraft-core::dawproject` |
| Live Audio (`cpal`), Hardware MIDI Input AND MIDI Output (`midir`) | `Implemented` | `synthcraft-core::rt`, `synthcraft-app::{audio_io, midi_io}` |
| CLAP `1.2.2` instrument plug-in (`SynthCraft.clap` with `CLAP_EXT_GUI`, MPE & Poly-Mod, cross-platform CI clean) | `Implemented; live-verified in SoundCraft & REAPER` | `synthcraft-clap`, `synthcraft-core::plugin` |
| VCV Rack 2 module (`SynthCraft 2.0.0`, polyphonic V/Oct, gate, CV inputs, bank loading, context menus) over C ABI | `Implemented; live-loaded in VCV Rack Free 2.6.6 (Win x64)` | `rack/`, `synthcraft-ffi` |
| WebAssembly AudioWorklet engine (`synthcraft_wasm.wasm` ~190 KB + `synthcraft-worklet.js`) | `Implemented` | `synthcraft-wasm` |
| Bundled SQLite Persistence (`%LOCALAPPDATA%\synthcraft\synthcraft.db`), schema v2, backup before migration, quarantine, background saves | `Implemented` | `synthcraft-core::db`, `synthcraft-app::saver` |
| Sampler: WAV, SFZ, SF2 banks, AI2 dual-layer Combi, 1988 12-bit DAC, free CC0 bank downloader | `Implemented` | `synthcraft-core::{sampler, banks}` |
| CLI (`--json`) + Sandboxed MCP `2026-07-28` Server (`75` tools) + Antigravity SEP-1865 Dashboard (`ui://synthcraft/dashboard.html`) | `Implemented` | `synthcraft-mcp` |
| Native `eframe`/`egui` 0.37 Studio (`15` Workbenches / `39` Subpages, 5 Skins, 4 Layouts, Contextual `? Guide`, high-contrast light skin) | `Implemented` | `synthcraft-app` |
| German user interface (workbench and subpage names only; panels, guides and messages are English) | `Partial` | `synthcraft-app::subapps` |
| Neural DDSP with trained weights (today: six built-in instrument profiles, no trained model) | `Planned` | `synthcraft-core::neural_ddsp` |
| Chat page connected to an AI model (today: a placeholder that points to the MCP tools) | `Planned` | `synthcraft-app::app` |
