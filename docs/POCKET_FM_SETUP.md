# Pocket 6-op FM hardware - setup notes

Status: 2026-11-30. Generic notes for a 27-key pocket 6-operator FM unit used with SynthCraft. No vendor names, no patch names, no song names on purpose.

## What it is in one paragraph

Small battery powered box: 6 sine operators, 32 algorithms, 128 voice slots in 4 banks of 32, 27 silicone mini keys with octave shift, mono-poly voicing, 6 built in effects (filter, chorus, phaser, distortion, delay, reverb), 7-mode arpeggiator, 16-step sequencer with 16 slots, color screen showing algorithm and waveform, 3.5 mm stereo out plus built in speaker, USB MIDI plus wireless MIDI plus 3.5 mm MIDI in, all usable at once, class compliant USB audio, about 12 h battery.

## Two roles with SynthCraft

### 1. As a mini controller for SynthCraft

- Plug with a data capable USB cable, direct port, no hub.
- In SynthCraft app leave MIDI input on Auto-Detect / Omni, or pick the pocket unit by name.
- Play the on screen piano and the pocket keys side by side. The pocket keys are not velocity sensitive, so set velocity curves in the DAW or play harder passages from a full size controller.
- Record into the 64-step sequencer with Live Rec, or export a Standard MIDI File and move it to the main DAW.

### 2. As a sound source to sample

- Keep the main DAW as the audio interface host. Take 3.5 mm stereo out from the pocket unit into a line input and record as audio. This avoids fighting over one ASIO device on Windows.
- In the Rust DAW there is MIDI input but no MIDI output to external gear yet, so sequence the pocket unit from the main DAW, and use the Rust DAW to record the audio, edit, mix and bounce.
- For picture work, treat the video editor DAW as audio only: bounce stems from the main DAW and lay them to picture.
- Windows MIDI is single client: only one program can open the pocket unit at a time. Close or disable it in one program before opening it in another.

## Safe first week workflow

1. Play stock. Try presets, arp modes, sequencer record and loop, effects on and off.
2. Check firmware on boot and note it. Update only on full charge plus USB power, with a data cable, no hub, and do not unplug mid write.
3. Back up voice banks and projects before any change. Bank formats differ between stock and community builds.
4. Record dry takes into `Documents\SynthCraft\Banks\<name>\`, one note per minor third across the useful range, 6 to 10 s each so the sustain settles, then write an SFZ with one region per file. Leave loop points out to use the automatic sustain loop, or add them by hand for a cleaner join.
5. Keep bounced audio outside this repository. Sample files are never committed here; only the manifest pins sources with SHA-256.

## Community builds - caution

Open and paid third party builds exist that turn the same box into a groovebox, drum machine, acid bass box, chord harp, sampler, or analog style poly synth. Most install from a desktop browser with WebUSB support in about a minute, and most descend from one shared open base.

Risk model that held up in practice:

- Flash is single bank, so an interrupted write can leave a black screen. The chip mask ROM holds a recovery disk mode that no write can erase, so a soft brick is recoverable over plain USB with community recovery scripts: backup whole flash twice, write only the firmware region, verify every byte.
- A hard brick shows no USB device at all and needs a small microcontroller dongle on the USB data lines to force ROM mode. That is a $10 part plus a cable, not soldering, but it is an afternoon lost.
- Only builds that touch the boot head or the calibration area carry true brick risk. Never restore another unit backup onto yours; calibration is per unit.
- Newer flash chips need newer installers. If an old installer cannot start on a new unit, stop and get a current build with a documented return path to stock.
- Rules that prevent almost all pain: backup first, return to stock between different community builds, data cable direct, no hub, keep power on, verify hash when provided, test the browser demo or emulator before flashing.

Recommendation used here: stay stock for a week, learn the 6-op sound, sample what you like into SynthCraft, then flash one stable open groovebox build only if you need drums or longer patterns. Keep the return to stock package on disk before you start.
