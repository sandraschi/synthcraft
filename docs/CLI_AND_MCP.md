# SynthCraft -- CLI & 75 MCP `2026-07-28` Tools Guide

Both the command-line tool (`synthcraft-mcp`) and the sandboxed MCP `2026-07-28` stdio server invoke the exact same `synthcraft_core::Command::dispatch` bus as the desktop UI.

## Launching the MCP Server (Sandbox Required)

To prevent external agents from reading or overwriting arbitrary files, MCP mode refuses to start unless both sandbox roots are explicitly provided:

```powershell
synthcraft-mcp --automation-read-root D:\AudioIn --automation-write-root D:\AudioOut mcp
```

## Tool Groups (`75` MCP Tools)

- **Engine, Status & Antigravity Dashboard**: `synth_status`, `synth_summary`, `synthcraft_dashboard` (SEP-1865 interactive `ui://synthcraft/dashboard.html`), `list_patches`, `load_patch`, `reset_factory_patches`, `set_patch_param` (incl. `vintage_slop`, `bass_comp`), `set_camelot_key`.
- **Oscillators, Filter, Envelope & Modulation**: `update_oscillators`, `update_filter`, `update_envelope_lfo`, `set_mod_route`, `clear_mod_matrix`, `set_arpeggiator`, `set_tuning`, `load_wavetable`, `list_wavetables`.
- **64-Step Sequencer, MIDI Depot & TR-808/909 Drums**: `set_sequencer_step`, `set_sequencer_length`, `apply_step_script`, `apply_euclid_rhythm`, `record_sequencer_notes`, `load_midi_depot_clip`, `export_midi_file`, `import_midi_file`, `load_drum_preset`.
- **1990 PCM, Extreme DSP, Sampler & FX**: `load_pcm_program`, `set_extreme_dsp`, `set_sampler_bank`, `set_fx`, `run_demo_showcase`.
- **3U Eurorack & External CLAP Host**: `list_rack_modules`, `add_rack_module`, `remove_rack_module`, `move_rack_module`, `set_rack_module_param`, `reset_rack_layout`, `list_rack_cables`, `connect_rack_cable`, `disconnect_rack_cable`, `reset_rack_cables`, `list_rack_presets`, `load_rack_preset`, `scan_clap_plugins`, `inspect_clap_plugin`, `configure_clap_host`, `get_clap_host_status`.
- **Next-Gen, Pro Lab, DDSP & Performance/Mastering**: `set_mseg_filter2`, `set_granular_spectral`, `run_genopatch`, `set_fm6_unison`, `set_studio_fx`, `set_physical_wdf`, `set_ddsp_timbre`, `set_perf_master`.
- **Audio Preview, Spectrum, WAV, CLAP, DJCraft & WASM**: `synthesize_preview`, `analyze_spectrum`, `render_wav_file`, `export_clap_manifest`, `export_djcraft_stem`, `export_dawproject`, `djcraft_live_status`, `forge_and_load_djcraft_deck`, `export_wasm_bundle`.
- **Pocket 6-Op FM Hardware Companion**: `pocket_cc_map`, `inspect_pocket_dump`, `pocket_sample_plan`, bank validation & SFZ export tools (see [`docs/POCKET_FM_SETUP.md`](POCKET_FM_SETUP.md)).
- **Live VCV Rack 2 HTTP Bridge**: 6 `vcv_bridge_*` tools for live module/patch/param control against a running VCV Rack 2 bridge.

## Live Step Script (original syntax)

Our own clean-room pattern language for the acid sequencer. No third party code or wording is used.

- Tokens are separated by whitespace, 1 to 64 steps, padded with rests to 16/32/48/64.
- `~ - . _` mean rest. `60`, `m60`, `midi:60` mean absolute MIDI. `+7` and `-5` mean semitone offsets from `--root-midi`.
- Trailing `!` means accent, trailing `>` means slide, trailing `*N` repeats a token N times (1 to 16).
- Example: `+0 +0 +7 +0 ~ +5 +3*2` with root 48 plays C2 C2 G2 C2 rest F2 D2 D2.
- `apply-euclid-rhythm --pulses 3 --steps 8` spreads 3 hits over 8 steps on the root note.

## Common CLI Examples

```powershell
# Inspect engine & 129 factory patches
synthcraft-mcp status --json
synthcraft-mcp list-patches

# Load a Cathedral Pipe Organ or Berlin Techno 808/909 kit
synthcraft-mcp load-patch --id organ_bach_toccata_tutti
synthcraft-mcp load-drum-preset tr909_berlin_techno
synthcraft-mcp set-sequencer-length --steps 64

# Live step script (original syntax) and pulse mask rhythm
synthcraft-mcp apply-step-script "+0 +0 +7 +0 ~ +5 +3 +7" --root-midi 48
synthcraft-mcp apply-euclid-rhythm --pulses 3 --steps 8 --root-midi 48

# Evolve a patch with multi-core Genopatch & render a 48 kHz WAV
synthcraft-mcp run-genopatch --target-preset acid_squelch --apply true
synthcraft-mcp render-wav --path exports/acid_128bpm.wav --duration-ms 2000

# DAW session: tempo, synth notes, drum notes and a stereo render (--no-audio for notes only)
synthcraft-mcp export-dawproject --path exports/session.dawproject --bars 8

# Fetch checksum-verified CC0 sample banks
synthcraft-mcp list-banks
synthcraft-mcp fetch-bank vsco2ce-cello-section-sus
```
