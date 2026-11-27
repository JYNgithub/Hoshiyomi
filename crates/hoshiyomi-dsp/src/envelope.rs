#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnvelopeParameters {
    pub attack: f64,
    pub decay: f64,
    pub sustain: f64,
    pub release: f64,
}

impl Default for EnvelopeParameters {
    fn default() -> Self {
        Self {
            attack: 0.02,
            decay: 0.25,
            sustain: 0.7,
            release: 0.4,
        }
    }
}

impl EnvelopeParameters {
    pub fn is_valid(self) -> bool {
        [self.attack, self.decay, self.release]
            .into_iter()
            .all(|time| time.is_finite() && (0.0..=30.0).contains(&time))
            && self.sustain.is_finite()
            && (0.0..=1.0).contains(&self.sustain)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EnvelopeStage {
    #[default]
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

/// Linear, sample-stepped ADSR. Retrigger begins at the current envelope level.
#[derive(Clone, Debug)]
pub(crate) struct AdsEnvelope {
    sample_rate: f64,
    pub(crate) parameters: EnvelopeParameters,
    pub(crate) stage: EnvelopeStage,
    pub(crate) value: f64,
    target: f64,
    step: f64,
    remaining: u64,
}

impl AdsEnvelope {
    pub(crate) fn new(sample_rate: f64, parameters: EnvelopeParameters) -> Self {
        Self {
            sample_rate,
            parameters,
            stage: EnvelopeStage::Idle,
            value: 0.0,
            target: 0.0,
            step: 0.0,
            remaining: 0,
        }
    }

    pub(crate) fn set_parameters(&mut self, parameters: EnvelopeParameters) {
        self.parameters = parameters;
    }

    pub(crate) fn is_active(&self) -> bool {
        self.stage != EnvelopeStage::Idle
    }

    pub(crate) fn note_on(&mut self) {
        self.start_segment(EnvelopeStage::Attack, 1.0, self.parameters.attack);
        self.skip_zero_length_stages();
    }

    pub(crate) fn note_off(&mut self) {
        if matches!(self.stage, EnvelopeStage::Idle | EnvelopeStage::Release) {
            return;
        }
        self.start_segment(EnvelopeStage::Release, 0.0, self.parameters.release);
        self.skip_zero_length_stages();
    }

    pub(crate) fn process_sample(&mut self) -> f64 {
        match self.stage {
            EnvelopeStage::Idle => 0.0,
            EnvelopeStage::Sustain => {
                self.value = self.parameters.sustain;
                self.value
            }
            EnvelopeStage::Attack | EnvelopeStage::Decay | EnvelopeStage::Release => {
                if self.remaining == 0 {
                    self.advance_stage();
                    return self.process_sample();
                }
                self.value += self.step;
                self.remaining -= 1;
                let output = self.value;
                if self.remaining == 0 {
                    self.value = self.target;
                    self.skip_zero_length_stages();
                }
                output
            }
        }
    }

    fn start_segment(&mut self, stage: EnvelopeStage, target: f64, duration: f64) {
        self.stage = stage;
        self.target = target;
        self.remaining = (duration * self.sample_rate).round() as u64;
        if self.remaining > 0 {
            self.step = (target - self.value) / self.remaining as f64;
        } else {
            self.step = 0.0;
            self.value = target;
        }
    }

    fn advance_stage(&mut self) {
        match self.stage {
            EnvelopeStage::Attack => self.start_segment(
                EnvelopeStage::Decay,
                self.parameters.sustain,
                self.parameters.decay,
            ),
            EnvelopeStage::Decay => {
                self.stage = EnvelopeStage::Sustain;
                self.value = self.parameters.sustain;
            }
            EnvelopeStage::Release => {
                self.stage = EnvelopeStage::Idle;
                self.value = 0.0;
                self.remaining = 0;
            }
            EnvelopeStage::Idle | EnvelopeStage::Sustain => {}
        }
    }

    fn skip_zero_length_stages(&mut self) {
        while matches!(
            self.stage,
            EnvelopeStage::Attack | EnvelopeStage::Decay | EnvelopeStage::Release
        ) && self.remaining == 0
        {
            self.advance_stage();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_decay_sustain_and_release_have_expected_levels() {
        let parameters = EnvelopeParameters {
            attack: 0.01,
            decay: 0.02,
            sustain: 0.25,
            release: 0.01,
        };
        let mut env = AdsEnvelope::new(1_000.0, parameters);
        env.note_on();
        assert!((env.process_sample() - 0.1).abs() < 1e-6);
        for _ in 1..10 {
            env.process_sample();
        }
        assert_eq!(env.stage, EnvelopeStage::Decay);
        for _ in 0..20 {
            env.process_sample();
        }
        assert_eq!(env.stage, EnvelopeStage::Sustain);
        assert!((env.process_sample() - 0.25).abs() < 1e-6);
        env.note_off();
        for _ in 0..10 {
            env.process_sample();
        }
        assert_eq!(env.stage, EnvelopeStage::Idle);
        assert_eq!(env.process_sample(), 0.0);
    }

    #[test]
    fn zero_length_stages_skip_and_retrigger_is_continuous() {
        let parameters = EnvelopeParameters {
            attack: 0.1,
            decay: 0.0,
            sustain: 0.5,
            release: 0.2,
        };
        let mut env = AdsEnvelope::new(1_000.0, parameters);
        env.note_on();
        for _ in 0..100 {
            env.process_sample();
        }
        assert_eq!(env.stage, EnvelopeStage::Sustain);
        env.note_off();
        for _ in 0..50 {
            env.process_sample();
        }
        let level = env.value;
        env.note_on();
        assert_eq!(env.value, level);
        assert_eq!(env.stage, EnvelopeStage::Attack);
        assert!(env.process_sample() > level);
    }

    #[test]
    fn parameters_are_validated() {
        assert!(EnvelopeParameters::default().is_valid());
        assert!(
            !EnvelopeParameters {
                attack: f64::NAN,
                ..EnvelopeParameters::default()
            }
            .is_valid()
        );
        assert!(!EnvelopeParameters { sustain: 1.1, ..EnvelopeParameters::default() }.is_valid());
    }
}
