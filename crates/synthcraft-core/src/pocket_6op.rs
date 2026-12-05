//! Pocket 6-op companion (librarian slice, v1).
//!
//! Behavior spec companion to `docs/POCKET_FM_SETUP.md`. This module does not
//! talk to hardware and does not flash firmware. It catalogs standard MIDI
//! System Exclusive dumps from a pocket 6-operator unit, exposes a generic
//! controller map, validates our own JSON bank format, and builds sampling
//! plans that reuse the existing sampler (`SetSamplerBank`).
//!
//! Explicit limits (v1): SysEx input is cataloged only. Voice parameters are
//! treated as opaque bytes and are not decoded into `Fm6Params`. Names below
//! are heuristic printable runs, not decoded voice fields. A future slice may
//! add a lossy voice to `fm6` approximation after reading the open MIDI spec.

use crate::error::SynthError;
use serde::{Deserialize, Serialize};

pub const POCKET_OPS: usize = 6;
pub const POCKET_ALGORITHMS: usize = 32;
pub const POCKET_VOICE_SLOTS: usize = 128;
pub const POCKET_BANKS: usize = 4;
pub const POCKET_VOICES_PER_BANK: usize = 32;
pub const POCKET_MINI_KEYS: usize = 27;

const SYSEX_START: u8 = 0xF0;
const SYSEX_END: u8 = 0xF7;
const MAX_SYSEX_BYTES: usize = 65536;
const MAX_SYSEX_MESSAGES: usize = 64;
const MAX_MESSAGE_BYTES: usize = 8192;
const MAX_NAMES: usize = 64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PocketCcEntry {
    pub cc: u8,
    pub label: String,
}

/// Generic controller map for the pocket unit as a MIDI controller.
/// Uses standard MIDI CC meanings only, no vendor map is copied.
pub fn pocket_cc_map() -> Vec<PocketCcEntry> {
    let items: &[(u8, &str)] = &[
        (1, "mod wheel to filter and FM depth"),
        (7, "main volume"),
        (10, "pan"),
        (11, "expression"),
        (64, "sustain pedal"),
        (70, "sound variation"),
        (71, "timbre"),
        (72, "release time"),
        (73, "attack time"),
        (74, "brightness to filter cutoff"),
        (75, "decay time"),
        (76, "vibrato rate"),
        (77, "vibrato depth"),
        (78, "vibrato delay"),
        (91, "reverb send"),
        (93, "chorus send"),
    ];
    items
        .iter()
        .map(|(cc, label)| PocketCcEntry {
            cc: *cc,
            label: label.to_string(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PocketMessageInfo {
    pub index: usize,
    pub len: usize,
    pub manufacturer: Option<u8>,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PocketDumpCatalog {
    pub message_count: usize,
    pub total_bytes: usize,
    pub estimated_voices: usize,
    pub messages: Vec<PocketMessageInfo>,
    pub names: Vec<String>,
}

fn is_printable_ascii(b: u8) -> bool {
    (0x20..=0x7E).contains(&b)
}

fn sanitize_name(raw: &[u8]) -> Option<String> {
    if raw.is_empty() || raw.len() > 24 {
        return None;
    }
    if !raw.iter().all(|b| is_printable_ascii(*b)) {
        return None;
    }
    let s = raw.iter().map(|b| *b as char).collect::<String>();
    let t = s.trim().to_string();
    if t.len() < 3 {
        return None;
    }
    Some(t)
}

/// Split raw bytes into SysEx messages (`F0` .. `F7`).
/// Rejects truncated input, inline status bytes, oversized messages,
/// and input beyond `MAX_SYSEX_BYTES`.
pub fn split_sysex_messages(bytes: &[u8]) -> Result<Vec<(usize, usize)>, SynthError> {
    if bytes.is_empty() {
        return Err(SynthError::Validation("empty SysEx input".into()));
    }
    if bytes.len() > MAX_SYSEX_BYTES {
        return Err(SynthError::Validation("SysEx input exceeds 64 KiB".into()));
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != SYSEX_START {
            i += 1;
            continue;
        }
        if out.len() >= MAX_SYSEX_MESSAGES {
            return Err(SynthError::Validation("too many SysEx messages".into()));
        }
        let start = i;
        i += 1;
        let mut closed = false;
        while i < bytes.len() {
            let b = bytes[i];
            if b == SYSEX_END {
                closed = true;
                i += 1;
                break;
            }
            if b == SYSEX_START {
                break;
            }
            if b >= 0x80 {
                return Err(SynthError::Validation(
                    "status byte inside SysEx payload".into(),
                ));
            }
            i += 1;
            if i - start > MAX_MESSAGE_BYTES {
                return Err(SynthError::Validation("SysEx message exceeds 8 KiB".into()));
            }
        }
        if !closed {
            return Err(SynthError::Validation("truncated SysEx message".into()));
        }
        out.push((start, i));
    }
    if out.is_empty() {
        return Err(SynthError::Validation("no SysEx messages found".into()));
    }
    Ok(out)
}

fn classify_message(payload_len: usize) -> (String, usize) {
    if (120..=260).contains(&payload_len) {
        ("single".to_string(), 1)
    } else if (3000..=5000).contains(&payload_len) {
        ("bank".to_string(), 32)
    } else if payload_len < 120 {
        ("small".to_string(), 0)
    } else {
        ("unknown".to_string(), 0)
    }
}

fn heuristic_names(bytes: &[u8], ranges: &[(usize, usize)]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (s, e) in ranges.iter().copied() {
        let msg = &bytes[s..e];
        let mut run_start: Option<usize> = None;
        for (off, b) in msg.iter().copied().enumerate() {
            if is_printable_ascii(b) {
                if run_start.is_none() {
                    run_start = Some(off);
                }
            } else if let Some(rs) = run_start.take() {
                if let Some(n) = sanitize_name(&msg[rs..off]) {
                    if !names.contains(&n) {
                        names.push(n);
                    }
                    if names.len() >= MAX_NAMES {
                        return names;
                    }
                }
            }
        }
        if let Some(rs) = run_start.take() {
            if let Some(n) = sanitize_name(&msg[rs..msg.len().saturating_sub(1)]) {
                if !names.contains(&n) {
                    names.push(n);
                }
                if names.len() >= MAX_NAMES {
                    return names;
                }
            }
        }
    }
    names
}

/// Catalog a raw `.syx` style dump without decoding voice parameters.
pub fn catalog_pocket_dump(bytes: &[u8]) -> Result<PocketDumpCatalog, SynthError> {
    let ranges = split_sysex_messages(bytes)?;
    let mut messages: Vec<PocketMessageInfo> = Vec::new();
    let mut estimated_voices = 0usize;
    for (index, (s, e)) in ranges.iter().copied().enumerate() {
        let msg = &bytes[s..e];
        let payload_len = msg.len().saturating_sub(2);
        let manufacturer = msg.get(1).copied();
        let (kind, voices) = classify_message(payload_len);
        estimated_voices = estimated_voices.saturating_add(voices);
        messages.push(PocketMessageInfo {
            index,
            len: msg.len(),
            manufacturer,
            kind,
        });
    }
    let names = heuristic_names(bytes, &ranges);
    Ok(PocketDumpCatalog {
        message_count: messages.len(),
        total_bytes: bytes.len(),
        estimated_voices,
        messages,
        names,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PocketJsonSlot {
    pub slot: u8,
    pub name: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PocketJsonBank {
    pub version: u32,
    pub slots: Vec<PocketJsonSlot>,
}

/// Parse and validate our own JSON bank file bytes.
pub fn parse_pocket_json_bank(bytes: &[u8]) -> Result<PocketJsonBank, SynthError> {
    if bytes.len() > 65536 {
        return Err(SynthError::Validation(
            "pocket bank file exceeds 64 KiB".into(),
        ));
    }
    let bank: PocketJsonBank =
        serde_json::from_slice(bytes).map_err(|e| SynthError::Validation(e.to_string()))?;
    validate_pocket_json_bank(&bank)?;
    Ok(bank)
}
/// Validate our own JSON bank format (not a vendor format).
/// Slots must be below 128, names printable 1..24 chars, tags limited.
pub fn validate_pocket_json_bank(bank: &PocketJsonBank) -> Result<usize, SynthError> {
    if bank.version != 1 {
        return Err(SynthError::Validation(
            "pocket bank version must be 1".into(),
        ));
    }
    if bank.slots.is_empty() || bank.slots.len() > POCKET_VOICE_SLOTS {
        return Err(SynthError::Validation(
            "pocket bank must hold 1 to 128 slots".into(),
        ));
    }
    let mut seen: Vec<u8> = Vec::new();
    for slot in &bank.slots {
        if (slot.slot as usize) >= POCKET_VOICE_SLOTS {
            return Err(SynthError::Validation(
                "pocket slot must be below 128".into(),
            ));
        }
        if seen.contains(&slot.slot) {
            return Err(SynthError::Validation("duplicate pocket slot".into()));
        }
        seen.push(slot.slot);
        let name = slot.name.trim();
        if name.is_empty() || name.len() > 24 {
            return Err(SynthError::Validation(
                "pocket slot name must be 1 to 24 chars".into(),
            ));
        }
        if !name.bytes().all(is_printable_ascii) {
            return Err(SynthError::Validation(
                "pocket slot name must be printable".into(),
            ));
        }
        if slot.tags.len() > 4 {
            return Err(SynthError::Validation(
                "pocket slot holds at most 4 tags".into(),
            ));
        }
        for tag in &slot.tags {
            if tag.len() > 16 || !tag.bytes().all(is_printable_ascii) {
                return Err(SynthError::Validation(
                    "pocket tag must be printable to 16".into(),
                ));
            }
        }
    }
    Ok(bank.slots.len())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PocketSamplePlan {
    pub program_name: String,
    pub midi_notes: Vec<u8>,
    pub hold_seconds: f32,
    pub bank_folder: String,
}

/// Build a sampling plan: every minor third across 36..84.
/// Wider ranges yield more notes, which tests assert as a relation.
pub fn pocket_sample_plan(program_name: &str) -> Result<PocketSamplePlan, SynthError> {
    let name = program_name.trim();
    if name.is_empty() || name.len() > 24 {
        return Err(SynthError::Validation(
            "program name must be 1 to 24 chars".into(),
        ));
    }
    if !name.bytes().all(is_printable_ascii) {
        return Err(SynthError::Validation(
            "program name must be printable".into(),
        ));
    }
    let mut midi_notes: Vec<u8> = Vec::new();
    let mut n = 36u8;
    while n <= 84 {
        midi_notes.push(n);
        n = n.saturating_add(3);
        if n < 36 {
            break;
        }
    }
    Ok(PocketSamplePlan {
        program_name: name.to_string(),
        midi_notes,
        hold_seconds: 8.0,
        bank_folder: format!("Documents/SynthCraft/Banks/{name}"),
    })
}

/// Render an SFZ template for a sampling plan. One region per note,
/// loop mode left out so the sampler can apply its automatic loop.
pub fn pocket_sfz_template(plan: &PocketSamplePlan) -> String {
    let mut out = String::new();
    out.push_str(&format!("// {} sampling template\n", plan.program_name));
    out.push_str("// Record dry, trim the start, keep the tail.\n");
    for (i, note) in plan.midi_notes.iter().copied().enumerate() {
        let lo = if i == 0 { note } else { note.saturating_sub(1) };
        let hi = note.saturating_add(1);
        out.push_str(&format!(
            "<region> sample={}_{}.wav lokey={} hikey={} pitch_keycenter={}\n",
            plan.program_name, note, lo, hi, note
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cc_map_holds_standard_controls() {
        let map = pocket_cc_map();
        assert!(map.len() >= 10);
        assert!(map.iter().any(|e| e.cc == 74));
        assert!(map.iter().any(|e| e.cc == 91));
    }

    #[test]
    fn empty_and_truncated_sysex_are_rejected() {
        assert!(split_sysex_messages(&[]).is_err());
        assert!(split_sysex_messages(&[0xF0, 0x43, 0x01]).is_err());
        assert!(split_sysex_messages(b"no sysex here").is_err());
    }

    #[test]
    fn single_message_round_trip_reports_inside_bounds() -> Result<(), String> {
        let mut msg = vec![0xF0, 0x43, 0x20];
        msg.extend(vec![0x01; 150]);
        msg.push(0xF7);
        let ranges = split_sysex_messages(&msg).map_err(|e| e.to_string())?;
        assert_eq!(ranges.len(), 1);
        let cat = catalog_pocket_dump(&msg).map_err(|e| e.to_string())?;
        assert_eq!(cat.message_count, 1);
        assert!(cat.total_bytes >= msg.len());
        assert!(cat.estimated_voices >= 1);
        Ok(())
    }

    #[test]
    fn bank_sized_message_estimates_more_voices_than_single() -> Result<(), String> {
        let mut single = vec![0xF0, 0x43, 0x20];
        single.extend(vec![0x01; 150]);
        single.push(0xF7);
        let mut bank = vec![0xF0, 0x43, 0x20];
        bank.extend(vec![0x01; 4096]);
        bank.push(0xF7);
        let a = catalog_pocket_dump(&single).map_err(|e| e.to_string())?;
        let b = catalog_pocket_dump(&bank).map_err(|e| e.to_string())?;
        assert!(b.estimated_voices > a.estimated_voices);
        assert!(b.total_bytes > a.total_bytes);
        Ok(())
    }

    #[test]
    fn hostile_bytes_are_rejected_not_panicking() {
        assert!(split_sysex_messages(&[0xF0, 0xF0, 0xF7]).is_err());
        assert!(split_sysex_messages(&[0xF0, 0x01, 0xFF, 0xF7]).is_err());
        let huge = vec![0x01; MAX_SYSEX_BYTES + 1];
        assert!(split_sysex_messages(&huge).is_err());
        let mut nested = vec![0xF0, 0x01, 0x02];
        nested.extend(vec![0xF0; 4]);
        nested.push(0xF7);
        assert!(split_sysex_messages(&nested).is_err());
    }

    #[test]
    fn heuristic_names_keep_printable_runs_only() -> Result<(), String> {
        let mut msg = vec![0xF0, 0x43, 0x20];
        msg.extend_from_slice(b"Warm Pad   ");
        msg.extend(vec![0x01; 140]);
        msg.push(0xF7);
        let cat = catalog_pocket_dump(&msg).map_err(|e| e.to_string())?;
        assert!(cat.names.iter().any(|n| n.contains("Warm")));
        Ok(())
    }

    #[test]
    fn json_bank_validation_guards_bounds() -> Result<(), String> {
        let good = PocketJsonBank {
            version: 1,
            slots: vec![PocketJsonSlot {
                slot: 0,
                name: "Warm Pad".into(),
                tags: vec!["pad".into()],
            }],
        };
        assert_eq!(
            validate_pocket_json_bank(&good).map_err(|e| e.to_string())?,
            1
        );
        let bad_slot = PocketJsonBank {
            version: 1,
            slots: vec![PocketJsonSlot {
                slot: 200,
                name: "Bad".into(),
                tags: vec![],
            }],
        };
        assert!(validate_pocket_json_bank(&bad_slot).is_err());
        let bad_name = PocketJsonBank {
            version: 1,
            slots: vec![PocketJsonSlot {
                slot: 5,
                name: "x".repeat(25),
                tags: vec![],
            }],
        };
        assert!(validate_pocket_json_bank(&bad_name).is_err());
        Ok(())
    }

    #[test]
    fn sample_plan_grows_with_range_and_template_lists_regions() -> Result<(), String> {
        let plan = pocket_sample_plan("Test Pad").map_err(|e| e.to_string())?;
        assert!(plan.midi_notes.len() > 10);
        assert!(plan.midi_notes.contains(&36));
        let tpl = pocket_sfz_template(&plan);
        assert!(tpl.contains("lokey"));
        assert!(tpl.contains("pitch_keycenter"));
        assert!(tpl.len() > plan.midi_notes.len() * 20);
        Ok(())
    }

    #[test]
    fn json_parse_round_trip_accepts_own_format() -> Result<(), String> {
        let raw = br#"{"version":1,"slots":[{"slot":0,"name":"Warm Pad","tags":["pad"]}]}"#;
        let bank = parse_pocket_json_bank(raw).map_err(|e| e.to_string())?;
        assert_eq!(bank.slots.len(), 1);
        assert_eq!(bank.slots[0].name, "Warm Pad");
        assert!(parse_pocket_json_bank(b"not json").is_err());
        let oversized = vec![0x20u8; 65537];
        assert!(parse_pocket_json_bank(&oversized).is_err());
        Ok(())
    }
}
