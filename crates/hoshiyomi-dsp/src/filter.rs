/// First-order low-pass filter with a smoothed cutoff-coefficient transition.
#[derive(Clone, Debug)]
pub(crate) struct OnePoleLowPass {
    sample_rate: f64,
    cutoff: f64,
    state: f64,
    alpha: f64,
    target_alpha: f64,
    alpha_step: f64,
    ramp_remaining: usize,
}

impl OnePoleLowPass {
    pub(crate) fn new(sample_rate: f64, cutoff: f64) -> Self {
        let alpha = Self::coefficient(sample_rate, cutoff);
        Self {
            sample_rate,
            cutoff,
            state: 0.0,
            alpha,
            target_alpha: alpha,
            alpha_step: 0.0,
            ramp_remaining: 0,
        }
    }

    pub(crate) fn set_cutoff(&mut self, cutoff: f64) {
        self.cutoff = cutoff;
        self.target_alpha = Self::coefficient(self.sample_rate, cutoff);
    }

    pub(crate) fn begin_block(&mut self, frames: usize) {
        self.ramp_remaining = frames;
        self.alpha_step = if frames > 0 {
            (self.target_alpha - self.alpha) / frames as f64
        } else {
            0.0
        };
    }

    pub(crate) fn process_sample(&mut self, input: f64) -> f64 {
        if self.ramp_remaining > 0 {
            self.alpha += self.alpha_step;
            self.ramp_remaining -= 1;
            if self.ramp_remaining == 0 {
                self.alpha = self.target_alpha;
            }
        }
        self.state += self.alpha * (input - self.state);
        self.state
    }

    pub(crate) fn reset(&mut self) {
        self.state = 0.0;
    }

    pub(crate) fn state(&self) -> f64 {
        self.state
    }

    fn coefficient(sample_rate: f64, cutoff: f64) -> f64 {
        1.0 - (-2.0 * std::f64::consts::PI * cutoff / sample_rate).exp()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_attenuates_high_frequency_more_than_low_frequency() {
        let sample_rate = 48_000.0;
        let mut low_filter = OnePoleLowPass::new(sample_rate, 250.0);
        let mut high_filter = OnePoleLowPass::new(sample_rate, 250.0);
        let mut low_power = 0.0;
        let mut high_power = 0.0;
        for n in 0..24_000 {
            let low = (std::f64::consts::TAU * 50.0 * n as f64 / sample_rate).sin();
            let high = (std::f64::consts::TAU * 5_000.0 * n as f64 / sample_rate).sin();
            let low_out = low_filter.process_sample(low);
            let high_out = high_filter.process_sample(high);
            if n >= 4_000 {
                low_power += low_out * low_out;
                high_power += high_out * high_out;
            }
        }
        assert!(low_power > high_power * 100.0);
    }

    #[test]
    fn cutoff_moves_smoothly_over_a_block() {
        let mut filter = OnePoleLowPass::new(48_000.0, 1_000.0);
        filter.begin_block(64);
        for _ in 0..64 {
            filter.process_sample(1.0);
        }
        let previous = filter.state();
        filter.set_cutoff(200.0);
        filter.begin_block(64);
        let first = filter.process_sample(1.0);
        assert!(first > previous);
    }

    #[test]
    fn reset_clears_filter_memory() {
        let mut filter = OnePoleLowPass::new(48_000.0, 1_000.0);
        filter.begin_block(1);
        filter.process_sample(1.0);
        filter.reset();
        assert_eq!(filter.state(), 0.0);
    }
}
