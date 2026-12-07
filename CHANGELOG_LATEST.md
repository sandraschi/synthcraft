# SynthCraft 0.6.0 (2026-12-07)

## Highlights
- **Live Analog Calibration (`VintageSlopParams` & ZDF Bass Compensation)**: Wired per-voice analog component tolerance, thermal drift (`VoiceTolerance`), and bass-preserving ladder resonance compensation (`zdf_bass_compensation_gain`) directly into `SynthRt`'s voice loop with live faceplate sliders on Workbench 1.
- **Hardware/Virtual MIDI Output (`midir`)**: Added `MidiOutHandle` (`list_output_ports`, `connect_output`, `send_note_on/off`, `send_all_notes_off`) and a MIDI Out console bar in Workbench 15 to drive external gear (Pocket 6-Op FM unit, hardware synths, or standalone GrandOrgue).
- **Live VCV Rack 2 HTTP Bridge & UI**: Integrated live VCV Rack 2 bridge client (`vcv_bridge.rs`), Workbench 1 UI (`vcv_bridge_ui.rs`), and 6 MCP tools (`vcv_bridge_*`).
- **Pocket 6-Op FM Companion Librarian**: Added `pocket_6op.rs` (CC map, dump inspection, sample plan, bank validation, SFZ export, and `docs/POCKET_FM_SETUP.md`).
- **Antigravity SEP-1865 MCP App Dashboard**: Embedded interactive `ui://synthcraft/dashboard.html` dashboard (`mcp_app.rs`), bringing the MCP `2026-07-28` server to **72 tools**.
- **CI, Cross-Platform CLAP, Sub-READMEs & Fresh Analysis**: Added GitHub Actions CI (`.github/workflows/ci.yml`), fixed non-Windows `synthcraft-clap` builds, added all 7 crate sub-READMEs, 4 desktop screenshots (`docs/screenshots/01..04.png`), and `docs/ANALYSIS_2026-12-04.md`.

## Verification
- `[craft-floor] ok synthcraft`
- `cargo clippy --workspace --all-targets -- -D warnings`: 0 warnings across all 7 workspace crates
- `cargo test --workspace`: all unit, integration, ABI, sandbox, WASM, and headless `egui_kittest` accessibility tests green (including 72-tool MCP assertion & 129-preset audio synthesis)
