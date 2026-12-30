# Getting started

This chapter takes you from installing SynthCraft to playing a preset, shaping a sound, building a short loop and rendering a `.wav` file.

## Install SynthCraft

- **Windows 10 / 11 (recommended)**: download and run `synthcraft-0.8.2-setup.exe` from GitHub Releases. It installs for your user account without administrator rights. Because the installer is unsigned, choose **More info -> Run anyway** if Windows SmartScreen prompts you.
- **Plain executables / portable zip / `.mcpb`**: also on the GitHub Release page with `SHA256SUMS.txt`.
- **CLAP DAW plug-in**: copy `SynthCraft.clap` into `%LOCALAPPDATA%\Programs\Common\CLAP` to use SynthCraft inside SoundCraft or REAPER (see [docs/PLUGINS.md](../PLUGINS.md)).
- **Linux and macOS**: build from source with `cargo build --release --workspace` (automated CI tests both platforms; desktop use has been verified by hand on Windows).

## Your first 5 minutes

1. **Turn your speakers down first**, then launch SynthCraft (or run `.\start.ps1`).
2. **Play a pattern**: press `Space` to start the sequencer on the first preset; press `Space` again to stop. Or open **Demo Showcase & Audition** and click the acid preset to hear a loop immediately with its live spectrum.
3. **Browse presets**: pick from 129 sounds in the **Patch** selector at the top, or step through them with `<` and `>`.
4. **Play live**: use computer keys `Z` to `M` and `Q` to `I`, or plug in a USB MIDI keyboard.
5. **Shape the sound**: turn the filter cutoff knob. Hold `Shift` while dragging for fine control, double-click any knob to reset it, and use `Ctrl+Z` / `Ctrl+Y` for 64-step undo/redo.
6. **Export audio**: patches auto-save to `%LOCALAPPDATA%\synthcraft\synthcraft.db`. To bounce audio, open **DJCraft Stem & WAV Forge** and render a 48 kHz `.wav`.

Press `F1` on any subpage for its built-in guide, or `Ctrl+K` for the Command Palette.
