# Troubleshooting, safety and shortcuts

## Hearing protection and studio safety

- **Start at low speaker volume**: modular feedback patches, high filter resonance and 6-op FM can spike loudness quickly. Keep the **Brickwall Limiter** enabled on the Mastering Bus.
- **Preset loudness**: all 129 presets are verified in CI to stay within safe peak bounds, though subjective loudness across presets has not been level-matched by ear yet.
- **Hosting external CLAP plugins**: `scan_clap_plugins` and the `CLAP HOST` rack slot load third-party native code into SynthCraft; host only plugins you trust.
- **External MIDI out**: notes and CC sent to a USB MIDI output play on connected hardware synths.

## Backups and known limitations (v0.8.2)

- **Patch database**: all patches auto-save to `%LOCALAPPDATA%\synthcraft\synthcraft.db` (with automatic pre-migration backups). Back this file up with your music projects.
- **MCP refuses to start**: verify both `--automation-read-root` and `--automation-write-root` exist on disk.
- **In-app Chat & Neural DDSP**: the Chat page in the app is currently a placeholder (not wired to an LLM yet), and Neural DDSP uses built-in instrument profiles rather than a trained model.
- **German locale**: sidebar page names are translated; inner controls remain in English.

---

## Keyboard and mouse shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Space` | Start / Stop sequencer |
| `Z` to `M` / `Q` to `I` | Play notes from computer keyboard |
| `<` / `>` | Previous / Next patch |
| `F1` | Open in-app guide for the current subpage |
| `Ctrl + K` | Open Command Palette |
| `Ctrl + ,` | Open Studio Settings |
| `Ctrl + Z` / `Ctrl + Y` | Undo / Redo (64-step history) |
| `Ctrl + Mouse Wheel` | Smooth UI zoom |
| `Shift + Drag` (on knob) | Fine knob adjustment |
| Double-click (on knob) | Reset knob to default |
