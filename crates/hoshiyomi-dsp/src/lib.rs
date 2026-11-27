//! Audio-device- and plugin-independent synthesizer DSP.
//!
//! The processing API is sample based so plugin adapters can apply MIDI and
//! parameter events at their exact sample offsets without allocating buffers.

mod engine;
mod envelope;
mod filter;
mod midi;
mod oscillator;
mod voice;

pub use engine::{DspError, SynthEngine};
pub use envelope::{EnvelopeParameters, EnvelopeStage};
pub use midi::midi_note_to_frequency;
pub use oscillator::Waveform;
