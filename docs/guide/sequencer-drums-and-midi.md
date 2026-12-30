# Sequencer, drums and MIDI

Build complete grooves inside SynthCraft using the 64-step acid sequencer, the 8-voice drum machine and live MIDI routing.

![SynthCraft 64-step acid sequencer and TR-808/909 drum machine](../screenshots/02_sequencer_drums.png)

## 64-step acid sequencer

- Program up to 64 steps (4 bars) with per-step **Accent**, **Slide** and note pitch.
- Use **Live Record** to capture notes from your computer keyboard (`Z`-`M`, `Q`-`I`) or a connected USB MIDI controller.
- Pair with the **Arpeggiator**, **1-Finger Chord Memory** (10 voicings), **Scale Lock** and **Riff Generator** in **Performance & Mastering Suite**.

## 8-voice drum machine

- Pure-Rust TR-808 / TR-909 style synthesis across 8 voices with 6 built-in kits, **Euclidean rhythm fills**, hi-hat choke and swing.
- Load drum presets directly from the UI or via CLI (`synthcraft-mcp load-drum-preset tr909_berlin_techno`).

## MIDI Depot, hardware out and microtonal tuning

- **MIDI Keyboard & MIDI Depot**: connects to USB MIDI keyboards (`midir`), includes a 25-key on-screen studio piano, 8 genre-authentic built-in MIDI patterns, and standard `.mid` import/export.
- **External synths**: SynthCraft can send notes and CC to external hardware MIDI ports (check your target port before playing so you do not trigger unexpected gear).
- **Microtonal tuning**: load Scala `.scl` tuning files alongside equal temperament.
