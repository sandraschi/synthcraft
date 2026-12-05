//! Voice-sum insert from storytold `craft-audio-dsp`.
//!
//! Flat `parametric_eq` then algorithmic `reverb`, built in [`StorytoldVoiceBus::new`].
//! [`StorytoldVoiceBus::process_frame`] does not allocate.

use craft_audio_dsp::{create_effect, AudioEffect};

pub struct StorytoldVoiceBus {
    eq: Option<Box<dyn AudioEffect>>,
    reverb: Option<Box<dyn AudioEffect>>,
}

impl StorytoldVoiceBus {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(1_000.0);
        let mut reverb = create_effect("reverb", sr, 2);
        if let Some(rv) = reverb.as_mut() {
            let _ = rv.set_param("mix", 15.0);
            let _ = rv.set_param("decay", 1.4);
            let _ = rv.set_param("size", 40.0);
            let _ = rv.set_param("damping", 50.0);
            let _ = rv.set_param("predelay", 12.0);
        }
        Self {
            eq: create_effect("parametric_eq", sr, 2),
            reverb,
        }
    }

    /// One stereo frame. Does not allocate.
    pub fn process_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        let mut l = [left];
        let mut r = [right];
        if let Some(eq) = self.eq.as_mut() {
            eq.process(&mut [&mut l[..], &mut r[..]]);
        }
        if let Some(reverb) = self.reverb.as_mut() {
            reverb.process(&mut [&mut l[..], &mut r[..]]);
        }
        (l[0], r[0])
    }
}

#[cfg(test)]
mod tests {
    use super::StorytoldVoiceBus;

    #[test]
    fn silence_stays_near_silence() {
        let mut bus = StorytoldVoiceBus::new(48_000.0);
        for _ in 0..256 {
            let (l, r) = bus.process_frame(0.0, 0.0);
            assert!(l.abs() < 1.0e-5 && r.abs() < 1.0e-5);
        }
    }

    #[test]
    fn reverb_keeps_a_tail() {
        let mut bus = StorytoldVoiceBus::new(48_000.0);
        let _ = bus.process_frame(1.0, 1.0);
        let mut tail = 0.0f32;
        for n in 0..9_600 {
            let (l, r) = bus.process_frame(0.0, 0.0);
            if n > 4_800 {
                tail += l.abs() + r.abs();
            }
            assert!(l.is_finite() && r.is_finite());
        }
        assert!(tail > 0.01);
    }
}
