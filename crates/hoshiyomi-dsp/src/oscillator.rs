use std::sync::OnceLock;

const TABLE_SIZE: usize = 2048;

static SINE_TABLE: OnceLock<[f32; TABLE_SIZE + 1]> = OnceLock::new();
static TRIANGLE_TABLE: OnceLock<[f32; TABLE_SIZE + 1]> = OnceLock::new();

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Waveform {
    #[default]
    Sine,
    Triangle,
}

/// Phase-continuous oscillator using linearly interpolated wavetable samples.
#[derive(Clone, Debug)]
pub(crate) struct WavetableOscillator {
    phase: f64,
    waveform: Waveform,
    sample_rate: f64,
}

impl WavetableOscillator {
    pub(crate) fn new(sample_rate: f64, waveform: Waveform) -> Self {
        // Initialize both tables during engine construction, never in rendering.
        let _ = sine_table();
        let _ = triangle_table();
        Self {
            phase: 0.0,
            waveform,
            sample_rate,
        }
    }

    pub(crate) fn set_waveform(&mut self, waveform: Waveform) {
        self.waveform = waveform;
    }

    pub(crate) fn reset_phase(&mut self) {
        self.phase = 0.0;
    }

    pub(crate) fn render_sample(&mut self, frequency: f64, amplitude: f32) -> f32 {
        let table = match self.waveform {
            Waveform::Sine => sine_table(),
            Waveform::Triangle => triangle_table(),
        };
        let position = self.phase * TABLE_SIZE as f64;
        let index = position as usize;
        let fraction = (position - index as f64) as f32;
        let sample = table[index] + (table[index + 1] - table[index]) * fraction;

        self.phase = (self.phase + frequency / self.sample_rate) % 1.0;
        sample * amplitude
    }

    #[cfg(test)]
    pub(crate) fn phase(&self) -> f64 {
        self.phase
    }
}

fn sine_table() -> &'static [f32; TABLE_SIZE + 1] {
    SINE_TABLE.get_or_init(|| {
        std::array::from_fn(|index| {
            let phase = (index % TABLE_SIZE) as f64 / TABLE_SIZE as f64;
            (std::f64::consts::TAU * phase).sin() as f32
        })
    })
}

fn triangle_table() -> &'static [f32; TABLE_SIZE + 1] {
    TRIANGLE_TABLE.get_or_init(|| {
        std::array::from_fn(|index| {
            let phase = (index % TABLE_SIZE) as f64 / TABLE_SIZE as f64;
            (1.0 - 4.0 * (phase - 0.5).abs()) as f32
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_tables_generate_finite_bounded_samples() {
        for waveform in [Waveform::Sine, Waveform::Triangle] {
            let mut oscillator = WavetableOscillator::new(48_000.0, waveform);
            let samples: Vec<_> = (0..4096)
                .map(|_| oscillator.render_sample(440.0, 0.7))
                .collect();
            assert!(samples.iter().all(|sample| sample.is_finite()));
            assert!(samples.iter().fold(0.0_f32, |peak, s| peak.max(s.abs())) <= 0.701);
            assert!(samples.iter().any(|sample| sample.abs() > 0.5));
        }
    }

    #[test]
    fn oscillator_phase_is_continuous_across_blocks() {
        let mut split = WavetableOscillator::new(48_000.0, Waveform::Sine);
        let mut whole = WavetableOscillator::new(48_000.0, Waveform::Sine);
        let split_samples: Vec<_> = (0..137)
            .chain(0..263)
            .map(|_| split.render_sample(311.0, 1.0))
            .collect();
        let whole_samples: Vec<_> = (0..400)
            .map(|_| whole.render_sample(311.0, 1.0))
            .collect();
        for (left, right) in split_samples.iter().zip(whole_samples.iter()) {
            assert!((left - right).abs() < 1e-6);
        }
        assert!((0.0..1.0).contains(&split.phase()));
    }

    #[test]
    fn phase_wraps_after_an_integer_number_of_cycles() {
        let mut oscillator = WavetableOscillator::new(48_000.0, Waveform::Sine);
        oscillator.phase = 0.75;
        for _ in 0..48_000 {
            oscillator.render_sample(1_000.0, 1.0);
        }
        assert!((oscillator.phase() - 0.75).abs() < 1e-9);
    }
}
