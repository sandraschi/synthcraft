# Cathedral pipe organ and sample banks

SynthCraft includes a dedicated 16-stop cathedral pipe organ console and a sample player supporting WAV, SFZ and SF2 instruments.

![SynthCraft Cathedral Pipe Organ Console](../screenshots/03_pipe_organ.png)

## 16-stop Cathedral Pipe Organ

Open workbench 15 (**Cathedral Pipe Organ & Bach MIDI**):

- **Two manuals and pedal**: 16 pipe stops with combination pistons, manual/pedal couplers, swell expression pedal, wind pressure and tremulant.
- **Historical tunings**: switch between equal temperament and four historical temperaments.
- **Bach MIDI Depot**: audition classic organ MIDI files directly through the console (see [docs/workbenches/15_pipe_organ.md](../workbenches/15_pipe_organ.md)).

## Sample banks (WAV, SFZ, SF2) and CC0 downloads

SynthCraft never commits bulky binary samples into the git repository. Instead, `banks/manifest.json` pins verified free CC0 sample packs by commit, SHA-256 and license, and downloads them into `Documents/SynthCraft/Banks`:

```powershell
synthcraft-mcp list-banks
synthcraft-mcp fetch-bank vsco2ce-cello-section-sus
```

For details on WAV/SFZ/SF2 loading and 1990s PCM kits, see [docs/SAMPLES_AND_M1.md](../SAMPLES_AND_M1.md).
