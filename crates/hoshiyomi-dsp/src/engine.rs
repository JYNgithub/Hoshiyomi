use crate::envelope::EnvelopeParameters;
use crate::midi::midi_note_to_frequency;
use crate::oscillator::Waveform;
use crate::voice::Voice;

const DEFAULT_POLYPHONY: usize = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DspError {
    InvalidSampleRate,
    InvalidPolyphony,
    InvalidMidiNote,
    NoteAboveNyquist,
    InvalidVelocity,
    InvalidVolume,
    InvalidCutoff,
    InvalidEnvelope,
}

impl std::fmt::Display for DspError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidSampleRate => "sample rate must be a positive finite value",
            Self::InvalidPolyphony => "polyphony must be positive",
            Self::InvalidMidiNote => "MIDI note must be between 0 and 127",
            Self::NoteAboveNyquist => "MIDI note frequency exceeds Nyquist",
            Self::InvalidVelocity => "velocity must be between 0 and 1",
            Self::InvalidVolume => "volume must be between 0 and 1",
            Self::InvalidCutoff => "filter cutoff must be positive and at most Nyquist",
            Self::InvalidEnvelope => "envelope parameters are out of range",
        };
        f.write_str(message)
    }
}

impl std::error::Error for DspError {}

/// Polyphonic block renderer with all voice memory allocated at construction.
#[derive(Clone, Debug)]
pub struct SynthEngine {
    sample_rate: f64,
    volume: f64,
    waveform: Waveform,
    polyphony: usize,
    envelope_parameters: EnvelopeParameters,
    filter_cutoff: f64,
    next_age: u64,
    current_volume: f64,
    voices: Vec<Voice>,
}

impl SynthEngine {
    pub fn new(sample_rate: f64) -> Result<Self, DspError> {
        Self::with_polyphony(sample_rate, DEFAULT_POLYPHONY)
    }

    pub fn with_polyphony(sample_rate: f64, polyphony: usize) -> Result<Self, DspError> {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return Err(DspError::InvalidSampleRate);
        }
        if polyphony == 0 {
            return Err(DspError::InvalidPolyphony);
        }
        let envelope_parameters = EnvelopeParameters::default();
        let filter_cutoff = 12_000.0_f64.min(sample_rate / 2.0);
        let mut voices = Vec::with_capacity(polyphony);
        for _ in 0..polyphony {
            voices.push(Voice::new(
                sample_rate,
                Waveform::Sine,
                envelope_parameters,
                filter_cutoff,
            ));
        }
        Ok(Self {
            sample_rate,
            volume: 0.8,
            waveform: Waveform::Sine,
            polyphony,
            envelope_parameters,
            filter_cutoff,
            next_age: 0,
            current_volume: 0.8,
            voices,
        })
    }

    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    pub fn volume(&self) -> f64 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f64) -> Result<(), DspError> {
        if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
            return Err(DspError::InvalidVolume);
        }
        self.volume = volume;
        Ok(())
    }

    pub fn set_waveform(&mut self, waveform: Waveform) {
        self.waveform = waveform;
        for voice in &mut self.voices {
            voice.set_waveform(waveform);
        }
    }

    pub fn waveform(&self) -> Waveform {
        self.waveform
    }

    pub fn set_envelope_parameters(
        &mut self,
        parameters: EnvelopeParameters,
    ) -> Result<(), DspError> {
        if !parameters.is_valid() {
            return Err(DspError::InvalidEnvelope);
        }
        self.envelope_parameters = parameters;
        for voice in &mut self.voices {
            voice.set_envelope_parameters(parameters);
        }
        Ok(())
    }

    pub fn envelope_parameters(&self) -> EnvelopeParameters {
        self.envelope_parameters
    }

    pub fn set_filter_cutoff(&mut self, cutoff: f64) -> Result<(), DspError> {
        if !cutoff.is_finite() || cutoff <= 0.0 || cutoff > self.sample_rate / 2.0 {
            return Err(DspError::InvalidCutoff);
        }
        self.filter_cutoff = cutoff;
        for voice in &mut self.voices {
            voice.set_filter_cutoff(cutoff);
        }
        Ok(())
    }

    pub fn filter_cutoff(&self) -> f64 {
        self.filter_cutoff
    }

    pub fn note_on(&mut self, note: u8, velocity: f64) -> Result<(), DspError> {
        if note > 127 {
            return Err(DspError::InvalidMidiNote);
        }
        if midi_note_to_frequency(note) > self.sample_rate / 2.0 {
            return Err(DspError::NoteAboveNyquist);
        }
        if !velocity.is_finite() || !(0.0..=1.0).contains(&velocity) {
            return Err(DspError::InvalidVelocity);
        }
        if velocity == 0.0 {
            self.note_off(note);
            return Ok(());
        }

        let matching = self
            .voices
            .iter()
            .position(|voice| voice.note() == Some(note) && voice.is_active());
        let inactive = self.voices.iter().position(|voice| !voice.is_active());
        let released = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, voice)| !voice.key_down())
            .min_by_key(|(_, voice)| voice.age())
            .map(|(index, _)| index);
        let oldest = self
            .voices
            .iter()
            .enumerate()
            .min_by_key(|(_, voice)| voice.age())
            .map(|(index, _)| index)
            .expect("the voice pool is non-empty");
        let index = matching.or(inactive).or(released).unwrap_or(oldest);

        self.next_age = self.next_age.wrapping_add(1);
        self.voices[index].start_note(note, velocity, self.next_age);
        Ok(())
    }

    pub fn note_off(&mut self, note: u8) {
        for voice in &mut self.voices {
            if voice.note() == Some(note) && voice.key_down() {
                voice.release();
            }
        }
    }

    pub fn all_notes_off(&mut self) {
        for voice in &mut self.voices {
            voice.release();
        }
    }

    pub fn begin_block(&mut self, frames: usize) {
        for voice in &mut self.voices {
            voice.begin_block(frames);
        }
    }

    /// Render one mono sample. `volume` can be the current per-sample host value.
    pub fn render_sample(&mut self, volume: f64) -> f32 {
        let gain = 1.0 / self.polyphony as f64;
        let mut sample = 0.0;
        for voice in &mut self.voices {
            if voice.is_active() {
                sample += voice.render_sample(gain);
            }
        }
        (sample * volume) as f32
    }

    /// Fill a mono slice and ramp output level across the block.
    pub fn render_into(&mut self, output: &mut [f32]) {
        self.begin_block(output.len());
        let step = if output.is_empty() {
            0.0
        } else {
            (self.volume - self.current_volume) / output.len() as f64
        };
        for (index, sample) in output.iter_mut().enumerate() {
            let volume = self.current_volume + step * (index + 1) as f64;
            *sample = self.render_sample(volume);
        }
        self.current_volume = self.volume;
        self.finish_block();
    }

    pub fn finish_block(&mut self) {
        for voice in &mut self.voices {
            voice.finish_if_silent();
        }
    }

    pub fn active_notes(&self) -> impl Iterator<Item = u8> + '_ {
        self.voices.iter().filter_map(|voice| {
            if voice.is_active() {
                voice.note()
            } else {
                None
            }
        })
    }

    pub fn held_notes(&self) -> impl Iterator<Item = u8> + '_ {
        self.voices.iter().filter_map(|voice| {
            if voice.key_down() {
                voice.note()
            } else {
                None
            }
        })
    }

    pub fn is_silent(&self) -> bool {
        !self.voices.iter().any(Voice::is_active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn immediate_envelope(release: f64) -> EnvelopeParameters {
        EnvelopeParameters {
            attack: 0.0,
            decay: 0.0,
            sustain: 0.8,
            release,
        }
    }

    #[test]
    fn engine_renders_silence_without_notes_and_sound_with_a_note() {
        let mut engine = SynthEngine::new(48_000.0).unwrap();
        let mut output = [0.0; 512];
        engine.render_into(&mut output);
        assert!(output.iter().all(|sample| *sample == 0.0));

        engine.set_envelope_parameters(immediate_envelope(0.02)).unwrap();
        engine.note_on(69, 1.0).unwrap();
        engine.render_into(&mut output);
        assert!(output.iter().any(|sample| sample.abs() > 0.0));
    }

    #[test]
    fn note_release_finishes_and_polyphony_steals_oldest_held_voice() {
        let mut engine = SynthEngine::with_polyphony(48_000.0, 2).unwrap();
        engine.set_envelope_parameters(immediate_envelope(0.02)).unwrap();
        engine.note_on(60, 1.0).unwrap();
        engine.note_on(64, 1.0).unwrap();
        engine.note_on(67, 1.0).unwrap();
        let mut notes = engine.held_notes().collect::<Vec<_>>();
        notes.sort_unstable();
        assert_eq!(notes, vec![64, 67]);

        engine.note_off(64);
        let mut release = [0.0; 2048];
        engine.render_into(&mut release);
        assert!(!engine.active_notes().any(|note| note == 64));
    }

    #[test]
    fn released_voice_is_stolen_before_a_held_voice() {
        let mut engine = SynthEngine::with_polyphony(48_000.0, 2).unwrap();
        engine.set_envelope_parameters(immediate_envelope(0.5)).unwrap();
        engine.note_on(60, 1.0).unwrap();
        engine.note_on(64, 1.0).unwrap();
        let mut block = [0.0; 32];
        engine.render_into(&mut block);
        engine.note_off(60);
        engine.note_on(67, 1.0).unwrap();
        let mut notes = engine.held_notes().collect::<Vec<_>>();
        notes.sort_unstable();
        assert_eq!(notes, vec![64, 67]);
    }

    #[test]
    fn repeated_note_retriggers_same_voice_and_all_notes_off_releases_all() {
        let mut engine = SynthEngine::new(48_000.0).unwrap();
        engine.note_on(60, 1.0).unwrap();
        engine.note_on(60, 0.5).unwrap();
        assert_eq!(engine.held_notes().count(), 1);
        engine.note_on(64, 1.0).unwrap();
        engine.all_notes_off();
        assert_eq!(engine.held_notes().count(), 0);
    }

    #[test]
    fn all_notes_off_renders_release_tails_to_silence() {
        let mut engine = SynthEngine::new(48_000.0).unwrap();
        engine
            .set_envelope_parameters(immediate_envelope(0.01))
            .unwrap();
        engine.note_on(60, 1.0).unwrap();
        engine.note_on(64, 1.0).unwrap();
        let mut attack = [0.0; 64];
        engine.render_into(&mut attack);
        engine.all_notes_off();
        let mut release = [0.0; 1_024];
        engine.render_into(&mut release);
        assert!(release.iter().all(|sample| sample.is_finite()));
        assert!(engine.is_silent());
    }

    #[test]
    fn waveform_and_filter_updates_apply_to_rendering() {
        let mut engine = SynthEngine::new(48_000.0).unwrap();
        engine.set_waveform(Waveform::Triangle);
        engine.set_filter_cutoff(1_500.0).unwrap();
        engine.note_on(57, 1.0).unwrap();
        let mut signal = [0.0; 1_024];
        engine.render_into(&mut signal);
        assert_eq!(engine.waveform(), Waveform::Triangle);
        assert_eq!(engine.filter_cutoff(), 1_500.0);
        assert!(signal.iter().all(|sample| sample.is_finite()));
    }

    #[test]
    fn rejects_invalid_configuration_and_cutoff_updates_atomically() {
        assert_eq!(SynthEngine::new(0.0).unwrap_err(), DspError::InvalidSampleRate);
        assert_eq!(
            SynthEngine::with_polyphony(48_000.0, 0).unwrap_err(),
            DspError::InvalidPolyphony
        );
        let mut engine = SynthEngine::new(48_000.0).unwrap();
        assert_eq!(engine.set_volume(f64::NAN), Err(DspError::InvalidVolume));
        assert_eq!(engine.set_filter_cutoff(-1.0), Err(DspError::InvalidCutoff));
        assert_eq!(engine.filter_cutoff(), 12_000.0);
        let mut low_rate = SynthEngine::new(8_000.0).unwrap();
        assert_eq!(low_rate.note_on(127, 1.0), Err(DspError::NoteAboveNyquist));
    }
}
