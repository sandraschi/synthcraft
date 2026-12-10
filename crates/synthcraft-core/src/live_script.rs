//! Live step script: original clean-room pattern language for the acid sequencer.
//!
//! This module is our own work. It was written without reading any
//! AGPL-licensed live-coding source. It shares no code or wording with
//! other pattern tools. Names are generic on purpose.
//!
//! Script syntax (whitespace separated, 1 to 64 tokens):
//! - `~`, `-`, `.`, `_` : rest (inactive step)
//! - `m60` or `midi:60` : absolute MIDI note 0 to 127
//! - `60` : absolute MIDI note 0 to 127
//! - `+7`, `-5` : semitone offset from the root note
//! - trailing `!` : accent, trailing `>` : slide (both allowed, any order)
//! - trailing `*N` : repeat the token N times (1 to 16), for example `+0*4`
//!
//! Example with root 48: `+0 +0 +7 +0 ~ +5 +3*2` plays eight steps.

use crate::error::SynthError;
use crate::model::SequencerStep;

/// One parsed script token before it is written into a patch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptStep {
    pub midi_note: u8,
    pub active: bool,
    pub accent: bool,
    pub slide: bool,
}

impl ScriptStep {
    fn rest(midi_note: u8) -> Self {
        Self {
            midi_note,
            active: false,
            accent: false,
            slide: false,
        }
    }
}

/// Round a step count up to a sequencer length (16, 32, 48 or 64).
pub fn target_len(n: usize) -> usize {
    match n {
        1..=16 => 16,
        17..=32 => 32,
        33..=48 => 48,
        _ => 64,
    }
}

/// Parse a live step script into individual steps.
pub fn parse_step_script(script: &str, root_midi: u8) -> Result<Vec<ScriptStep>, SynthError> {
    let tokens: Vec<&str> = script.split_whitespace().collect();
    if tokens.is_empty() {
        return Err(SynthError::Validation(
            "Step script is empty. Give 1 to 64 whitespace separated tokens.".into(),
        ));
    }
    let mut out: Vec<ScriptStep> = Vec::new();
    for token in tokens {
        let (core, repeat) = split_repeat(token)?;
        let step = parse_token(core, root_midi)?;
        for _ in 0..repeat {
            out.push(step);
            if out.len() > 64 {
                return Err(SynthError::Validation(
                    "Step script is longer than 64 steps.".into(),
                ));
            }
        }
    }
    if out.is_empty() {
        return Err(SynthError::Validation("Step script is empty.".into()));
    }
    Ok(out)
}

fn split_repeat(token: &str) -> Result<(&str, usize), SynthError> {
    match token.rsplit_once('*') {
        Some((left, right)) if !left.is_empty() && !right.is_empty() => {
            let n: usize = right.parse().map_err(|_| {
                SynthError::Validation(format!("Bad repeat count in token '{token}'"))
            })?;
            if !(1..=16).contains(&n) {
                return Err(SynthError::Validation(format!(
                    "Repeat count in token '{token}' must be 1 to 16"
                )));
            }
            Ok((left, n))
        }
        _ => Ok((token, 1)),
    }
}

fn parse_token(core: &str, root_midi: u8) -> Result<ScriptStep, SynthError> {
    if matches!(core, "~" | "-" | "." | "_" | "rest") {
        return Ok(ScriptStep::rest(root_midi));
    }
    let (mut base, accent, slide) = strip_articulation(core);
    if base.is_empty() {
        return Err(SynthError::Validation(format!(
            "Bad token '{core}': nothing left after articulation marks"
        )));
    }
    // Absolute `midi:60` or `m60`.
    if let Some(num) = base.strip_prefix("midi:") {
        let midi = parse_midi(num)?;
        return Ok(ScriptStep {
            midi_note: midi,
            active: true,
            accent,
            slide,
        });
    }
    if let Some(num) = base.strip_prefix('m') {
        if !num.is_empty() {
            let midi = parse_midi(num)?;
            return Ok(ScriptStep {
                midi_note: midi,
                active: true,
                accent,
                slide,
            });
        }
        base = "m";
    }
    // Explicit offset `+N` / `-N` from root.
    if let Some(rest) = base.strip_prefix('+') {
        let off: i16 = rest
            .parse()
            .map_err(|_| SynthError::Validation(format!("Bad offset token '{core}'")))?;
        return Ok(ScriptStep {
            midi_note: apply_offset(root_midi, off, core)?,
            active: true,
            accent,
            slide,
        });
    }
    if base.starts_with('-') && base.len() > 1 {
        let off: i16 = base
            .parse()
            .map_err(|_| SynthError::Validation(format!("Bad offset token '{core}'")))?;
        return Ok(ScriptStep {
            midi_note: apply_offset(root_midi, off, core)?,
            active: true,
            accent,
            slide,
        });
    }
    // Plain number means absolute MIDI.
    let midi = parse_midi(base)?;
    Ok(ScriptStep {
        midi_note: midi,
        active: true,
        accent,
        slide,
    })
}

fn strip_articulation(core: &str) -> (&str, bool, bool) {
    let mut base = core;
    let mut accent = false;
    let mut slide = false;
    while let Some(last) = base.chars().last() {
        match last {
            '!' => {
                accent = true;
                base = &base[..base.len() - 1];
            }
            '>' => {
                slide = true;
                base = &base[..base.len() - 1];
            }
            _ => break,
        }
    }
    (base, accent, slide)
}

fn parse_midi(raw: &str) -> Result<u8, SynthError> {
    let v: i16 = raw.parse().map_err(|_| {
        SynthError::Validation(format!("Bad MIDI value '{raw}': expected 0 to 127"))
    })?;
    if !(0..=127).contains(&v) {
        return Err(SynthError::Validation(format!(
            "MIDI value '{raw}' is outside 0 to 127"
        )));
    }
    Ok(v as u8)
}

fn apply_offset(root: u8, off: i16, token: &str) -> Result<u8, SynthError> {
    let v = i16::from(root) + off;
    if !(0..=127).contains(&v) {
        return Err(SynthError::Validation(format!(
            "Token '{token}' leaves MIDI range 0 to 127"
        )));
    }
    Ok(v as u8)
}

/// Build a Bjorklund-style pulse mask (`steps` 2 to 64, `pulses` 1 to `steps`).
pub fn euclid_rhythm(
    pulses: usize,
    steps: usize,
    root_midi: u8,
) -> Result<Vec<ScriptStep>, SynthError> {
    if !(2..=64).contains(&steps) {
        return Err(SynthError::Validation(
            "Euclid steps must be 2 to 64".into(),
        ));
    }
    if pulses == 0 || pulses > steps {
        return Err(SynthError::Validation(format!(
            "Euclid pulses must be 1 to {steps}"
        )));
    }
    let mut out = Vec::with_capacity(steps);
    for i in 0..steps {
        let hit = (i * pulses) % steps < pulses;
        if hit {
            out.push(ScriptStep {
                midi_note: root_midi,
                active: true,
                accent: i == 0,
                slide: false,
            });
        } else {
            out.push(ScriptStep::rest(root_midi));
        }
    }
    Ok(out)
}

/// Write script steps into a patch, padding with rests to 16/32/48/64.
/// Returns the sequencer length.
pub fn apply_steps_to_patch(
    patch: &mut crate::model::SynthPatch,
    steps: &[ScriptStep],
    root_midi: u8,
) -> usize {
    let target = target_len(steps.len().max(1));
    let mut seq: Vec<SequencerStep> = Vec::with_capacity(target);
    for i in 0..target {
        match steps.get(i) {
            Some(s) => seq.push(SequencerStep {
                step_index: i,
                midi_note: s.midi_note,
                velocity: if s.accent { 0.95 } else { 0.80 },
                gate_pct: if s.accent { 0.75 } else { 0.55 },
                accent: s.accent,
                slide: s.slide,
                active: s.active,
            }),
            None => seq.push(SequencerStep {
                step_index: i,
                midi_note: root_midi,
                velocity: 0.80,
                gate_pct: 0.55,
                accent: false,
                slide: false,
                active: false,
            }),
        }
    }
    patch.steps = seq;
    target
}

#[cfg(test)]
mod tests {
    use super::{apply_steps_to_patch, euclid_rhythm, parse_step_script, target_len};
    use crate::model::SynthPatch;

    fn seed_patch() -> SynthPatch {
        crate::SynthEngine::factory_seed().active_patch().clone()
    }

    #[test]
    fn parses_notes_offsets_and_rests() {
        let parsed = parse_step_script("+0 +7 ~ 60 m62 midi:64", 48);
        assert!(parsed.is_ok());
        let steps = parsed.unwrap_or_default();
        assert_eq!(steps.len(), 6);
        assert_eq!(steps[0].midi_note, 48);
        assert_eq!(steps[1].midi_note, 55);
        assert!(!steps[2].active);
        assert_eq!(steps[3].midi_note, 60);
        assert_eq!(steps[4].midi_note, 62);
        assert_eq!(steps[5].midi_note, 64);
    }

    #[test]
    fn parses_articulation_and_repeat() {
        let parsed = parse_step_script("+0! +2> +4!>*2", 48);
        assert!(parsed.is_ok());
        let steps = parsed.unwrap_or_default();
        assert_eq!(steps.len(), 4);
        assert!(steps[0].accent);
        assert!(steps[1].slide);
        assert!(steps[2].accent && steps[2].slide);
        assert_eq!(steps[3].midi_note, 52);
    }

    #[test]
    fn rejects_empty_and_out_of_range() {
        assert!(parse_step_script("", 48).is_err());
        assert!(parse_step_script("200", 48).is_err());
        assert!(parse_step_script("+200", 48).is_err());
    }

    #[test]
    fn euclid_three_of_eight_hits_three_steps() {
        let parsed = euclid_rhythm(3, 8, 48);
        assert!(parsed.is_ok());
        let steps = parsed.unwrap_or_default();
        assert_eq!(steps.len(), 8);
        let hits = steps.iter().filter(|s| s.active).count();
        assert_eq!(hits, 3);
        assert!(steps[0].active);
    }

    #[test]
    fn apply_pads_to_sixteen_and_sets_flags() {
        let mut patch = seed_patch();
        let parsed = parse_step_script("+0! ~", 48);
        assert!(parsed.is_ok());
        let steps = parsed.unwrap_or_default();
        let len = apply_steps_to_patch(&mut patch, &steps, 48);
        assert_eq!(len, 16);
        assert_eq!(patch.steps.len(), 16);
        assert!(patch.steps[0].active && patch.steps[0].accent);
        assert!(!patch.steps[1].active);
        assert!(!patch.steps[15].active);
    }

    #[test]
    fn target_len_rounds_up() {
        assert_eq!(target_len(8), 16);
        assert_eq!(target_len(17), 32);
        assert_eq!(target_len(40), 48);
        assert_eq!(target_len(60), 64);
    }
}
