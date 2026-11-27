use crate::envelope::{AdsEnvelope, EnvelopeParameters};
use crate::filter::OnePoleLowPass;
use crate::midi::midi_note_to_frequency;
use crate::oscillator::{Waveform, WavetableOscillator};

const TAIL_THRESHOLD: f64 = 1e-6;

#[derive(Clone, Debug)]
pub(crate) struct Voice {
    oscillator: WavetableOscillator,
    envelope: AdsEnvelope,
    filter: OnePoleLowPass,
    note: Option<u8>,
    frequency: f64,
    velocity: f64,
    key_down: bool,
    age: u64,
}

impl Voice {
    pub(crate) fn new(
        sample_rate: f64,
        waveform: Waveform,
        envelope_parameters: EnvelopeParameters,
        filter_cutoff: f64,
    ) -> Self {
        Self {
            oscillator: WavetableOscillator::new(sample_rate, waveform),
            envelope: AdsEnvelope::new(sample_rate, envelope_parameters),
            filter: OnePoleLowPass::new(sample_rate, filter_cutoff),
            note: None,
            frequency: 0.0,
            velocity: 0.0,
            key_down: false,
            age: 0,
        }
    }

    pub(crate) fn is_active(&self) -> bool {
        self.envelope.is_active() || self.filter.state().abs() > TAIL_THRESHOLD
    }

    pub(crate) fn start_note(&mut self, note: u8, velocity: f64, age: u64) {
        if !self.is_active() {
            self.oscillator.reset_phase();
            self.filter.reset();
        }
        self.note = Some(note);
        self.frequency = midi_note_to_frequency(note);
        self.velocity = velocity;
        self.key_down = true;
        self.age = age;
        self.envelope.note_on();
    }

    pub(crate) fn release(&mut self) {
        if self.key_down {
            self.key_down = false;
            self.envelope.note_off();
        }
    }

    pub(crate) fn render_sample(&mut self, gain: f64) -> f64 {
        let sample = self
            .oscillator
            .render_sample(self.frequency, (self.velocity * gain) as f32)
            as f64;
        let envelope = self.envelope.process_sample();
        self.filter.process_sample(sample * envelope)
    }

    pub(crate) fn set_waveform(&mut self, waveform: Waveform) {
        self.oscillator.set_waveform(waveform);
    }

    pub(crate) fn set_envelope_parameters(&mut self, parameters: EnvelopeParameters) {
        self.envelope.set_parameters(parameters);
    }

    pub(crate) fn set_filter_cutoff(&mut self, cutoff: f64) {
        self.filter.set_cutoff(cutoff);
    }

    pub(crate) fn begin_block(&mut self, frames: usize) {
        self.filter.begin_block(frames);
    }

    pub(crate) fn finish_if_silent(&mut self) {
        if !self.is_active() {
            self.note = None;
            self.frequency = 0.0;
            self.velocity = 0.0;
            self.key_down = false;
        }
    }

    pub(crate) fn note(&self) -> Option<u8> {
        self.note
    }

    pub(crate) fn key_down(&self) -> bool {
        self.key_down
    }

    pub(crate) fn age(&self) -> u64 {
        self.age
    }
}
