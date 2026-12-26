//! DAWproject (`.dawproject`) export: the open session format several DAWs import.
//!
//! The file is a ZIP with `project.xml`, `metadata.xml` and, when asked for, a stereo render of
//! the pattern. The project holds a tempo, a note track for the synth sequencer, a note track
//! for the drum machine (General MIDI keys) and an audio track with the render.
//!
//! Note times follow the sequencer in [`crate::rt`]: swing, gate length, slides and the shared
//! wrap of unequal synth and drum lengths. A test plays the engine and compares the two.
//!
//! The format has no place for a glide between two notes, and no instrument is assigned to the
//! note tracks; both are reported in [`DawprojectReport::warnings`] or the docs, not hidden.

use crate::drums::{DrumVoiceKind, DRUM_MAX_STEPS, DRUM_VOICE_COUNT};
use crate::error::SynthError;
use crate::rt::SynthRt;
use crate::{compute_rack_routing, SynthEngine, SynthPatch, TuningPreset, APP_VERSION};
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;
use serde::Serialize;
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// Longest export in bars of 4/4.
pub const MAX_BARS: usize = 32;

/// Path of the rendered mix inside the archive.
pub const AUDIO_ENTRY: &str = "audio/synthcraft_mix.wav";

const STEP_BEATS: f64 = 0.25;
const EPS: f64 = 1e-6;
/// Loudness of an accented step in the engine, relative to a plain one.
const ACCENT_GAIN: f32 = 1.35;
/// A plain drum hit relative to an accented one (0.85 against 1.25 in `DrumSynth::trigger`).
const DRUM_PLAIN_VELOCITY: f64 = 0.68;
const MIDI_DRUM_CHANNEL: u8 = 9;

/// One note, times in quarter-note beats from the start of the arrangement.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct NoteEvent {
    pub time: f64,
    pub duration: f64,
    pub key: u8,
    pub velocity: f64,
}

/// The sequencer and drum pattern written out as notes.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PatternNotes {
    pub synth: Vec<NoteEvent>,
    pub drums: Vec<NoteEvent>,
    /// Slides between two different pitches. They come out as legato notes without the glide.
    pub glides: usize,
}

/// What an export wrote, and what it could not carry over.
#[derive(Debug, Clone, Serialize)]
pub struct DawprojectReport {
    pub bars: usize,
    pub bpm: f64,
    pub synth_notes: usize,
    pub drum_notes: usize,
    pub audio_entry: Option<String>,
    pub bytes: usize,
    pub warnings: Vec<String>,
}

fn gm_drum_key(kind: DrumVoiceKind) -> u8 {
    match kind {
        DrumVoiceKind::Kick => 36,
        DrumVoiceKind::Snare => 38,
        DrumVoiceKind::Clap => 39,
        DrumVoiceKind::ClosedHat => 42,
        DrumVoiceKind::OpenHat => 46,
        DrumVoiceKind::LowTom => 45,
        DrumVoiceKind::Cowbell => 56,
        DrumVoiceKind::Cymbal => 49,
    }
}

fn round6(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

fn tempo(patch: &SynthPatch) -> f64 {
    f64::from(patch.bpm.clamp(40.0, 240.0))
}

/// Write `bars` bars of the sequencer and drum machine out as notes, the way the engine plays
/// them.
pub fn pattern_notes(patch: &SynthPatch, bars: usize) -> PatternNotes {
    let end = bars as f64 * 4.0;
    let steps = &patch.steps;
    let drums = &patch.drums;
    let synth_len = steps.len().max(1);
    let drum_len = if drums.enabled {
        drums.length.clamp(1, DRUM_MAX_STEPS)
    } else {
        synth_len
    };
    let cycle = synth_len.max(drum_len);
    let swing = f64::from(drums.swing.clamp(0.50, 0.75));
    let any_solo = drums.tracks.iter().any(|t| t.solo);

    let mut out = PatternNotes::default();
    // True while the last synth note is still held by the sequencer.
    let mut held = false;
    let mut held_velocity = 0.0_f32;
    let mut time = 0.0_f64;
    let mut step = 0_usize;

    while time < end - EPS {
        let ratio = if step.is_multiple_of(2) {
            swing
        } else {
            1.0 - swing
        };
        let step_beats = STEP_BEATS * 2.0 * ratio;

        if drums.enabled {
            for (kind, track) in DrumVoiceKind::ALL
                .iter()
                .zip(&drums.tracks)
                .take(DRUM_VOICE_COUNT)
            {
                let hit = track.step_state(step % drum_len);
                if hit == 0 || track.mute || (any_solo && !track.solo) {
                    continue;
                }
                out.drums.push(NoteEvent {
                    time,
                    duration: step_beats,
                    key: gm_drum_key(*kind),
                    velocity: if hit >= 2 { 1.0 } else { DRUM_PLAIN_VELOCITY },
                });
            }
        }

        if let (Some(cur), Some(next)) = (
            steps.get(step % synth_len),
            steps.get((step + 1) % synth_len),
        ) {
            if cur.active {
                let key = cur.midi_note.min(127);
                let legato = cur.slide && held;
                let same_pitch = out.synth.last().is_some_and(|n| n.key == key);
                // A slide keeps the envelope and velocity of the note it came from.
                if !legato {
                    held_velocity = cur.velocity.clamp(0.05, 1.0);
                }
                if !(legato && same_pitch) {
                    if legato {
                        out.glides += 1;
                    }
                    let gain = if cur.accent { ACCENT_GAIN } else { 1.0 };
                    out.synth.push(NoteEvent {
                        time,
                        duration: 0.0,
                        key,
                        velocity: f64::from((held_velocity * gain).min(1.0)),
                    });
                }
                let gate = STEP_BEATS * f64::from(cur.gate_pct.clamp(0.1, 1.0));
                held = gate >= step_beats || (next.active && next.slide);
                let note_end = time + if held { step_beats } else { gate };
                if let Some(note) = out.synth.last_mut() {
                    note.duration = note_end - note.time;
                }
            } else {
                held = false;
            }
        }

        time += step_beats;
        step = (step + 1) % cycle;
    }

    for note in out.synth.iter_mut().chain(out.drums.iter_mut()) {
        note.duration = round6(note.duration.min(end - note.time));
        note.time = round6(note.time);
        note.velocity = round6(note.velocity);
    }
    out
}

/// Render the pattern in stereo through the same engine and rack wiring as live playback.
fn render_mix(
    engine: &SynthEngine,
    frames: usize,
    sample_rate: u32,
    warnings: &mut Vec<String>,
) -> (Vec<f32>, Vec<f32>) {
    let patch = engine.active_patch();
    let mut rt = SynthRt::new(sample_rate as f32, patch.clone());
    let mut load = |spec: Option<&String>| {
        let spec = spec?;
        match crate::sampler::load_cached(spec) {
            Ok(bank) => Some(bank),
            Err(e) => {
                warnings.push(format!(
                    "Sample bank '{spec}' did not load, the audio is rendered without it: {e}"
                ));
                None
            }
        }
    };
    rt.set_bank(load(patch.sampler.bank.as_ref()));
    rt.set_bank_b(load(patch.sampler.bank_b.as_ref()));
    let routing = compute_rack_routing(&engine.rack_modules, &engine.rack_cables);
    if engine.clap_host.plugin_path.is_some() && routing.clap_host_mix > 0.001 {
        warnings
            .push("The external CLAP plug-in in the rack is not part of the rendered audio".into());
    }
    rt.set_routing(routing);
    rt.set_playing(true);
    let mut left = vec![0.0_f32; frames];
    let mut right = vec![0.0_f32; frames];
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        rt.process_stereo(l, r);
    }
    (left, right)
}

/// Stereo 24-bit PCM WAV in memory.
fn wav_bytes(left: &[f32], right: &[f32], sample_rate: u32) -> Vec<u8> {
    let data = (left.len().min(right.len()) * 6) as u32;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16_u32.to_le_bytes());
    b.extend_from_slice(&1_u16.to_le_bytes());
    b.extend_from_slice(&2_u16.to_le_bytes());
    b.extend_from_slice(&sample_rate.to_le_bytes());
    b.extend_from_slice(&(sample_rate * 6).to_le_bytes());
    b.extend_from_slice(&6_u16.to_le_bytes());
    b.extend_from_slice(&24_u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    for (l, r) in left.iter().zip(right) {
        for s in [l, r] {
            let v = (s.clamp(-1.0, 1.0) * 8_388_607.0).round() as i32;
            b.extend_from_slice(&v.to_le_bytes()[..3]);
        }
    }
    b
}

/// Drop characters XML 1.0 cannot hold, escaped or not.
fn xml_text(s: &str) -> String {
    s.chars()
        .filter(|&c| {
            matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && c != '\u{FFFE}' && c != '\u{FFFF}')
        })
        .collect()
}

struct Xml {
    w: Writer<Vec<u8>>,
}

type Attrs<'a> = &'a [(&'a str, &'a str)];

impl Xml {
    fn new() -> Result<Self, SynthError> {
        let mut x = Self {
            w: Writer::new_with_indent(Vec::new(), b' ', 2),
        };
        x.event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
        Ok(x)
    }

    fn event(&mut self, e: Event<'_>) -> Result<(), SynthError> {
        self.w
            .write_event(e)
            .map_err(|e| SynthError::Serialization(e.to_string()))
    }

    fn open(&mut self, name: &str, attrs: Attrs<'_>) -> Result<(), SynthError> {
        self.event(Event::Start(
            BytesStart::new(name).with_attributes(attrs.iter().copied()),
        ))
    }

    fn empty(&mut self, name: &str, attrs: Attrs<'_>) -> Result<(), SynthError> {
        self.event(Event::Empty(
            BytesStart::new(name).with_attributes(attrs.iter().copied()),
        ))
    }

    fn close(&mut self, name: &str) -> Result<(), SynthError> {
        self.event(Event::End(BytesEnd::new(name)))
    }

    fn text_element(&mut self, name: &str, text: &str) -> Result<(), SynthError> {
        self.open(name, &[])?;
        self.event(Event::Text(BytesText::new(text)))?;
        self.close(name)
    }
}

/// Mixer channel of a track. `id` prefixes the ids of the channel and its controls.
fn write_channel(
    x: &mut Xml,
    id: &str,
    role: &str,
    destination: Option<&str>,
) -> Result<(), SynthError> {
    let channel = format!("{id}_channel");
    let mut attrs = vec![
        ("audioChannels", "2"),
        ("role", role),
        ("solo", "false"),
        ("id", channel.as_str()),
    ];
    if let Some(d) = destination {
        attrs.push(("destination", d));
    }
    x.open("Channel", &attrs)?;
    x.empty(
        "Mute",
        &[
            ("value", "false"),
            ("id", &format!("{id}_mute")),
            ("name", "Mute"),
        ],
    )?;
    x.empty(
        "Pan",
        &[
            ("max", "1"),
            ("min", "0"),
            ("unit", "normalized"),
            ("value", "0.5"),
            ("id", &format!("{id}_pan")),
            ("name", "Pan"),
        ],
    )?;
    x.empty(
        "Volume",
        &[
            ("max", "2"),
            ("min", "0"),
            ("unit", "linear"),
            ("value", "1"),
            ("id", &format!("{id}_volume")),
            ("name", "Volume"),
        ],
    )?;
    x.close("Channel")
}

struct TrackSpec<'a> {
    id: &'a str,
    name: String,
    content: &'a str,
    color: &'a str,
}

fn write_note_lane(
    x: &mut Xml,
    track: &TrackSpec<'_>,
    notes: &[NoteEvent],
    channel: u8,
    beats: &str,
) -> Result<(), SynthError> {
    let id = track.id;
    x.open("Lanes", &[("track", id), ("id", &format!("{id}_lanes"))])?;
    x.open("Clips", &[("id", &format!("{id}_clips"))])?;
    x.open(
        "Clip",
        &[
            ("time", "0"),
            ("duration", beats),
            ("playStart", "0"),
            ("name", &track.name),
        ],
    )?;
    x.open("Notes", &[("id", &format!("{id}_notes"))])?;
    let channel = channel.to_string();
    for n in notes {
        x.empty(
            "Note",
            &[
                ("time", &n.time.to_string()),
                ("duration", &n.duration.to_string()),
                ("channel", &channel),
                ("key", &n.key.to_string()),
                ("vel", &n.velocity.to_string()),
                ("rel", "0"),
            ],
        )?;
    }
    for tag in ["Notes", "Clip", "Clips", "Lanes"] {
        x.close(tag)?;
    }
    Ok(())
}

fn write_audio_lane(
    x: &mut Xml,
    track: &TrackSpec<'_>,
    beats: &str,
    seconds: f64,
    sample_rate: u32,
) -> Result<(), SynthError> {
    let id = track.id;
    let seconds = seconds.to_string();
    x.open("Lanes", &[("track", id), ("id", &format!("{id}_lanes"))])?;
    x.open("Clips", &[("id", &format!("{id}_clips"))])?;
    x.open(
        "Clip",
        &[
            ("time", "0"),
            ("duration", beats),
            ("contentTimeUnit", "beats"),
            ("playStart", "0"),
            ("name", &track.name),
        ],
    )?;
    x.open(
        "Warps",
        &[
            ("contentTimeUnit", "seconds"),
            ("timeUnit", "beats"),
            ("id", &format!("{id}_warps")),
        ],
    )?;
    x.open(
        "Audio",
        &[
            ("channels", "2"),
            ("duration", &seconds),
            ("sampleRate", &sample_rate.to_string()),
            ("id", &format!("{id}_file")),
        ],
    )?;
    x.empty("File", &[("path", AUDIO_ENTRY)])?;
    x.close("Audio")?;
    x.empty("Warp", &[("time", "0"), ("contentTime", "0")])?;
    x.empty("Warp", &[("time", beats), ("contentTime", &seconds)])?;
    for tag in ["Warps", "Clip", "Clips", "Lanes"] {
        x.close(tag)?;
    }
    Ok(())
}

fn project_xml(
    patch: &SynthPatch,
    notes: &PatternNotes,
    bars: usize,
    audio: Option<(f64, u32)>,
) -> Result<Vec<u8>, SynthError> {
    let beats = (bars * 4).to_string();
    let name = xml_text(&patch.name);
    let synth = (!notes.synth.is_empty()).then(|| TrackSpec {
        id: "synth",
        name: name.clone(),
        content: "notes",
        color: "#22d3ee",
    });
    let drums = (!notes.drums.is_empty()).then(|| TrackSpec {
        id: "drums",
        name: format!("Drums: {}", xml_text(&patch.drums.kit_name)),
        content: "notes",
        color: "#f59e0b",
    });
    let mix = audio.map(|a| {
        (
            TrackSpec {
                id: "mix",
                name: format!("{name} (SynthCraft mix)"),
                content: "audio",
                color: "#a78bfa",
            },
            a,
        )
    });

    let mut x = Xml::new()?;
    x.open("Project", &[("version", "1.0")])?;
    x.empty(
        "Application",
        &[("name", "SynthCraft"), ("version", APP_VERSION)],
    )?;
    x.open("Transport", &[])?;
    x.empty(
        "Tempo",
        &[
            ("max", "666"),
            ("min", "20"),
            ("unit", "bpm"),
            ("value", &tempo(patch).to_string()),
            ("id", "tempo"),
            ("name", "Tempo"),
        ],
    )?;
    x.empty(
        "TimeSignature",
        &[
            ("denominator", "4"),
            ("numerator", "4"),
            ("id", "time_signature"),
        ],
    )?;
    x.close("Transport")?;

    x.open("Structure", &[])?;
    for t in synth
        .iter()
        .chain(drums.iter())
        .chain(mix.iter().map(|(t, _)| t))
    {
        x.open(
            "Track",
            &[
                ("contentType", t.content),
                ("loaded", "true"),
                ("id", t.id),
                ("name", &t.name),
                ("color", t.color),
            ],
        )?;
        write_channel(&mut x, t.id, "regular", Some("master_channel"))?;
        x.close("Track")?;
    }
    x.open(
        "Track",
        &[
            ("contentType", "audio notes"),
            ("loaded", "true"),
            ("id", "master"),
            ("name", "Master"),
        ],
    )?;
    write_channel(&mut x, "master", "master", None)?;
    x.close("Track")?;
    x.close("Structure")?;

    x.open("Arrangement", &[("id", "arrangement")])?;
    x.open(
        "Lanes",
        &[("timeUnit", "beats"), ("id", "arrangement_lanes")],
    )?;
    if let Some(t) = &synth {
        write_note_lane(&mut x, t, &notes.synth, 0, &beats)?;
    }
    if let Some(t) = &drums {
        write_note_lane(&mut x, t, &notes.drums, MIDI_DRUM_CHANNEL, &beats)?;
    }
    if let Some((t, (seconds, sample_rate))) = &mix {
        write_audio_lane(&mut x, t, &beats, *seconds, *sample_rate)?;
    }
    x.close("Lanes")?;
    x.close("Arrangement")?;
    x.close("Project")?;
    Ok(x.w.into_inner())
}

fn metadata_xml(patch: &SynthPatch) -> Result<Vec<u8>, SynthError> {
    let mut x = Xml::new()?;
    x.open("MetaData", &[])?;
    x.text_element("Title", &xml_text(&patch.name))?;
    x.text_element("Genre", &xml_text(&patch.category))?;
    x.text_element(
        "Comment",
        &format!(
            "Exported by SynthCraft {APP_VERSION}. Key: {}",
            xml_text(&patch.camelot_key)
        ),
    )?;
    x.close("MetaData")?;
    Ok(x.w.into_inner())
}

/// Build a `.dawproject` archive of `bars` bars of the active patch in memory.
pub fn dawproject_bytes(
    engine: &SynthEngine,
    bars: usize,
    include_audio: bool,
) -> Result<(Vec<u8>, DawprojectReport), SynthError> {
    if !(1..=MAX_BARS).contains(&bars) {
        return Err(SynthError::Validation(format!(
            "bars must be 1 to {MAX_BARS}, got {bars}"
        )));
    }
    let patch = engine.active_patch();
    let notes = pattern_notes(patch, bars);
    if notes.synth.is_empty() && notes.drums.is_empty() {
        return Err(SynthError::Validation(
            "Nothing to export: the sequencer has no active steps and the drum machine is off or empty"
                .into(),
        ));
    }

    let mut warnings = Vec::new();
    if notes.glides > 0 {
        warnings.push(format!(
            "{} slide(s) are written as legato notes; the glide itself is only in the audio",
            notes.glides
        ));
    }
    if patch.tuning != TuningPreset::default() {
        warnings.push(format!(
            "Notes are plain MIDI keys; the tuning '{}' is only in the audio",
            patch.tuning.label()
        ));
    }

    let mut audio = None;
    if include_audio {
        let sample_rate = engine.sample_rate_hz.clamp(8000, 96_000);
        let seconds = bars as f64 * 4.0 * 60.0 / tempo(patch);
        let frames = (seconds * f64::from(sample_rate)).round() as usize;
        let (left, right) = render_mix(engine, frames, sample_rate, &mut warnings);
        audio = Some((
            wav_bytes(&left, &right, sample_rate),
            frames as f64 / f64::from(sample_rate),
            sample_rate,
        ));
    }

    let project = project_xml(patch, &notes, bars, audio.as_ref().map(|a| (a.1, a.2)))?;
    let metadata = metadata_xml(patch)?;
    let mut entries: Vec<(&str, &[u8])> =
        vec![("project.xml", &project), ("metadata.xml", &metadata)];
    if let Some((wav, _, _)) = &audio {
        entries.push((AUDIO_ENTRY, wav));
    }

    let zip_err = |e: zip::result::ZipError| SynthError::Io(format!("dawproject zip: {e}"));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        zip.start_file(name, options).map_err(zip_err)?;
        zip.write_all(data)
            .map_err(|e| SynthError::Io(format!("dawproject zip: {e}")))?;
    }
    let bytes = zip.finish().map_err(zip_err)?.into_inner();

    let report = DawprojectReport {
        bars,
        bpm: tempo(patch),
        synth_notes: notes.synth.len(),
        drum_notes: notes.drums.len(),
        audio_entry: audio.is_some().then(|| AUDIO_ENTRY.to_string()),
        bytes: bytes.len(),
        warnings,
    };
    Ok((bytes, report))
}

/// Export the active patch as a `.dawproject` file. The extension is required, because DAWs
/// pick the importer by it.
pub fn write_dawproject_file(
    engine: &SynthEngine,
    path: &Path,
    bars: usize,
    include_audio: bool,
) -> Result<DawprojectReport, SynthError> {
    let ok = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("dawproject"));
    if !ok {
        return Err(SynthError::Validation(format!(
            "The file name must end in .dawproject: {}",
            path.display()
        )));
    }
    let (bytes, report) = dawproject_bytes(engine, bars, include_audio)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .map_err(|e| SynthError::Io(format!("create_dir_all failed: {e}")))?;
    }
    std::fs::write(path, &bytes)
        .map_err(|e| SynthError::Io(format!("write dawproject failed: {e}")))?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::Reader;
    use std::collections::HashSet;
    use std::io::Read;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn swung_engine() -> SynthEngine {
        let mut eng = SynthEngine::factory_seed();
        let p = eng.active_patch_mut();
        p.bpm = 120.0;
        p.drums = crate::DrumMachinePatch::preset("tr808_electro");
        p.drums.swing = 0.66;
        eng
    }

    /// Drive the real engine sample by sample and compare its step changes with the export.
    #[test]
    fn drum_notes_start_when_the_engine_plays_the_step() {
        let mut eng = swung_engine();
        let p = eng.active_patch_mut();
        for t in &mut p.drums.tracks {
            t.steps.fill(0);
        }
        p.drums.tracks[3].steps.fill(1);
        let sr = 8000.0_f64;
        let notes = pattern_notes(p, 2);
        let mut rt = SynthRt::new(sr as f32, p.clone());
        rt.set_playing(true);
        let mut starts = vec![0.0_f64];
        let (mut l, mut r) = ([0.0_f32; 1], [0.0_f32; 1]);
        let mut last = rt.current_step();
        for i in 1..=(4.0 * sr) as usize {
            rt.process_stereo(&mut l, &mut r);
            if rt.current_step() != last {
                last = rt.current_step();
                starts.push(i as f64 / sr * 2.0);
            }
        }
        assert!(starts.len() >= notes.drums.len());
        assert_eq!(notes.drums.len(), 32);
        for (n, s) in notes.drums.iter().zip(&starts) {
            assert!((n.time - s).abs() < 0.002, "note {} engine {s}", n.time);
        }
    }

    #[test]
    fn slides_on_one_pitch_tie_and_slides_between_pitches_are_reported() {
        let mut eng = SynthEngine::factory_seed();
        assert!(eng.select_patch("ambient_glass_choir").is_ok());
        let tied = pattern_notes(eng.active_patch(), 1);
        assert_eq!(tied.synth.len(), 2);
        assert_eq!(tied.glides, 0);
        assert!((tied.synth[0].duration - tied.synth[1].time).abs() < 1e-5);

        eng.active_patch_mut().steps[4].midi_note += 3;
        let glide = pattern_notes(eng.active_patch(), 1);
        assert!(glide.glides > 0);
        assert!(glide.synth.len() > tied.synth.len());
    }

    #[test]
    fn muted_and_unsoloed_drums_are_left_out() {
        let mut eng = swung_engine();
        let all = pattern_notes(eng.active_patch(), 2).drums.len();
        eng.active_patch_mut().drums.tracks[0].mute = true;
        let muted = pattern_notes(eng.active_patch(), 2).drums;
        assert!(muted.len() < all && muted.iter().all(|n| n.key != 36));
        eng.active_patch_mut().drums.tracks[1].solo = true;
        let solo = pattern_notes(eng.active_patch(), 2).drums;
        assert!(!solo.is_empty() && solo.iter().all(|n| n.key == 38));
    }

    #[test]
    fn archive_is_readable_with_unique_ids_resolved_references_and_matching_audio() -> TestResult {
        let mut eng = swung_engine();
        eng.active_patch_mut().name = "Bass <&\"> \u{1} Grün".into();
        let (bytes, report) = dawproject_bytes(&eng, 2, true)?;
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
        let mut xml = String::new();
        zip.by_name("project.xml")?.read_to_string(&mut xml)?;
        let mut wav = Vec::new();
        zip.by_name(AUDIO_ENTRY)?.read_to_end(&mut wav)?;
        assert!(zip.by_name("metadata.xml").is_ok());

        let mut ids = HashSet::new();
        let mut refs = Vec::new();
        let mut names = Vec::new();
        let mut note_count = 0;
        let mut audio_seconds = 0.0_f64;
        let mut reader = Reader::from_str(&xml);
        loop {
            match reader.read_event()? {
                Event::Eof => break,
                Event::Start(e) | Event::Empty(e) => {
                    let tag = e.name().as_ref().to_vec();
                    if tag == b"Note" {
                        note_count += 1;
                    }
                    for a in e.attributes() {
                        let a = a?;
                        let v = a
                            .normalized_value(quick_xml::XmlVersion::Explicit1_0)?
                            .into_owned();
                        match a.key.as_ref() {
                            b"id" => assert!(ids.insert(v.clone()), "duplicate id {v}"),
                            b"track" | b"destination" => refs.push(v),
                            b"name" => names.push(v),
                            b"duration" if tag == b"Audio" => audio_seconds = v.parse()?,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        assert!(refs.iter().all(|r| ids.contains(r)), "dangling: {refs:?}");
        assert!(names.iter().any(|n| n == "Bass <&\">  Grün"), "{names:?}");
        assert_eq!(note_count, report.synth_notes + report.drum_notes);

        let frames = (wav.len() - 44) as f64 / 6.0;
        assert!((frames / f64::from(eng.sample_rate_hz) - audio_seconds).abs() < 1e-6);
        assert!((audio_seconds - 4.0).abs() < 0.001);
        assert!(wav[44..].iter().any(|&b| b != 0));
        Ok(())
    }

    #[test]
    fn empty_patterns_bad_lengths_and_wrong_extensions_are_refused() {
        let mut eng = SynthEngine::factory_seed();
        assert!(dawproject_bytes(&eng, 0, false).is_err());
        assert!(dawproject_bytes(&eng, MAX_BARS + 1, false).is_err());
        assert!(write_dawproject_file(&eng, Path::new("x.zip"), 1, false).is_err());
        eng.active_patch_mut().drums.enabled = false;
        for s in &mut eng.active_patch_mut().steps {
            s.active = false;
        }
        assert!(dawproject_bytes(&eng, 4, false).is_err());
    }
}
