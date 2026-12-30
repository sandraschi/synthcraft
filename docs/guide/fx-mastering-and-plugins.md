# FX, mastering, DAW plugins and DJCraft bridge

Finish your sound inside SynthCraft's mastering chain, drop it into a DAW or VCV Rack 2, or sync it live with DJCraft.

## Studio FX Rack, Vocoder and Mastering Bus

- **Reorderable Studio FX Rack** (**Pro Lab**): OTT 3-band compressor, Convolution IR reverb, Shimmer reverb, Chorus and Analog Tape.
- **16-Band Analog Vocoder** and **8-Scene Crossfader / 4-Corner XY Morph Pad** (**Performance & Mastering Suite**).
- **Studio Mastering Bus**: 4-Band EQ, Sub-Bass Mono (`<120 Hz`), Mid/Side width and a **Brickwall Limiter** (keep the limiter enabled when experimenting with high resonance, feedback or FM).

## DAW plug-in (`SynthCraft.clap`) and VCV Rack 2

- **CLAP `1.2.2`**: `SynthCraft.clap` (`dev.sandraschi.synthcraft`) includes its embedded UI, MPE and per-note Poly-Mod; verified in SoundCraft and REAPER on Windows.
- **VCV Rack 2**: `SynthCraft 2.0.0` builds from source and loads natively in VCV Rack Free 2.6.6 on Windows (see [docs/PLUGINS.md](../PLUGINS.md)).
- **DAW session export**: export `.dawproject` files (`export-dawproject`) validated against the official schema.

## DJCraft Live Bridge & WAV Stem Forge

Open **DJCraft Stem & WAV Forge**:
- Syncs live tempo with **DJCraft** over DJCraft's local `live.port` (`DJLink`), exposes `DJPD` pads and `DJFX` stereo routing, locks to Camelot harmonic keys, and renders 48 kHz `.wav` stems ready to drop onto a DJCraft deck.
