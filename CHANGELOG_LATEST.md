# SynthCraft v0.8.1

- **Claude Desktop bundle fixed.** The 0.8.0 bundle never started. This one does, and asks for two folders when you install it: one it may read from and one it may save to. Remove the old bundle first.
- **The plug-in is back.** `SynthCraft.clap` (Windows) was missing from 0.7.0 and 0.8.0.
- New README, current pictures and corrected documents. The sounds and the app are otherwise the same as in 0.8.0.

## Install

- **App:** download the per-user `synthcraft-0.8.1-setup.exe`. It needs no admin rights and adds a Start menu entry and an uninstaller. The plain `.exe` files and the portable zip work without installing.
- **Plug-in:** copy `SynthCraft.clap` to `%LOCALAPPDATA%\Programs\Common\CLAP`, then rescan plug-ins in your music software.
- **Claude Desktop:** open `synthcraft-v0.8.1.mcpb`.

`SHA256SUMS.txt` lists the checksums. The files are not signed: Windows SmartScreen may ask, choose "More info", then "Run anyway". The owner's manual (PDF and EPUB) is with [release 0.8.0](https://github.com/sandraschi/synthcraft/releases/tag/v0.8.0) and still applies.

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

# SynthCraft v0.8.0

Changes since v0.7.0:

- fix(mcp): negotiate protocolVersion on initialize instead of hardcoding 2026-07-28

## Install

Download the per-user `synthcraft-0.8.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---


# SynthCraft v0.7.0

Changes since v0.6.0:

- docs(help): HELP.md gets the seven Help Center sections
- feat(sequencer): add original live step script and euclid rhythm commands
- synthcraft: organ MIDI folder comes from SYNTHCRAFT_ORGAN_MIDI_DIR
- docs(booklet): add parallel EPUB 3 Owner's Manual and prominent README links
- docs(booklet): embed inline UI screenshots directly on explained workbench pages
- docs(booklet): switch cover & back-cover subtitle to high-contrast #F1F5F9 on #101622
- docs(booklet): typeset 22-page A5 Studio Owner's Manual natively with Storytold DesignCraft
- docs(readme): streamline friendly root README (no leporello) and expand dedicated sub-README stack

## Install

Download the per-user `synthcraft-0.7.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---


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
