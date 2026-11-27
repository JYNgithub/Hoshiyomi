use std::sync::Arc;
use std::sync::atomic::{AtomicU16, Ordering};

use hoshiyomi_dsp::{EnvelopeParameters, SynthEngine, Waveform};
use truce::prelude::*;
use truce_egui::EguiEditor;

mod editor;

const KEY_COUNT: usize = 13;
const FIRST_NOTE: u8 = 60;

/// Lock-free state shared by the editor and audio processor for on-screen
/// keyboard notes and the active-key display. UI edits take effect at the next
/// audio block boundary; host MIDI retains its sample-accurate event offsets.
#[derive(Default)]
pub struct UiNoteState {
    pressed: AtomicU16,
    active: AtomicU16,
}

impl UiNoteState {
    fn pressed(&self) -> u16 {
        self.pressed.load(Ordering::Relaxed)
    }

    fn set_pressed(&self, mask: u16) {
        self.pressed.store(mask, Ordering::Relaxed);
    }

    fn set_active(&self, mask: u16) {
        self.active.store(mask, Ordering::Relaxed);
    }

    fn active(&self) -> u16 {
        self.active.load(Ordering::Relaxed)
    }
}

#[derive(ParamEnum, Debug, Default)]
pub enum WaveformChoice {
    #[default]
    Sine,
    Triangle,
}

#[derive(Params)]
pub struct HoshiyomiParams {
    #[param(name = "Waveform", default = 0)]
    pub waveform: EnumParam<WaveformChoice>,

    #[param(
        name = "Volume",
        range = "linear(0, 1)",
        default = 0.8,
        unit = "%",
        smooth = "linear(20)"
    )]
    pub volume: FloatParam,

    #[param(
        name = "Filter Cutoff",
        range = "log(20, 20000)",
        default = 12000.0,
        unit = "Hz",
        smooth = "exp(10)"
    )]
    pub filter_cutoff: FloatParam,

    #[param(name = "Attack", range = "linear(0, 30)", default = 0.02, unit = "s")]
    pub attack: FloatParam,

    #[param(name = "Decay", range = "linear(0, 30)", default = 0.25, unit = "s")]
    pub decay: FloatParam,

    #[param(name = "Sustain", range = "linear(0, 1)", default = 0.7)]
    pub sustain: FloatParam,

    #[param(name = "Release", range = "linear(0, 30)", default = 0.4, unit = "s")]
    pub release: FloatParam,

    #[skip]
    pub note_state: Arc<UiNoteState>,
}

pub struct Hoshiyomi;

pub struct HoshiyomiDsp {
    engine: SynthEngine,
    sample_rate: f64,
    ui_note_mask: u16,
}

impl Default for HoshiyomiDsp {
    fn default() -> Self {
        Self {
            engine: SynthEngine::new(48_000.0).expect("the default sample rate is valid"),
            sample_rate: 48_000.0,
            ui_note_mask: 0,
        }
    }
}

impl PluginLogic for Hoshiyomi {
    type Params = HoshiyomiParams;
    type DspState = HoshiyomiDsp;

    fn init(_params: &Self::Params, _context: &InitContext) -> Self::DspState {
        HoshiyomiDsp {
            engine: SynthEngine::new(48_000.0).expect("the default sample rate is valid"),
            sample_rate: 48_000.0,
            ui_note_mask: 0,
        }
    }

    fn bus_layouts() -> Vec<BusLayout> {
        BusLayout::stereo_and_mono_output()
    }

    fn reset(state: &mut Self::DspState, _params: &Self::Params, config: &AudioConfig) {
        state.sample_rate = config.sample_rate;
        state.engine = SynthEngine::new(config.sample_rate)
            .expect("the host provides a positive sample rate");
        state.ui_note_mask = 0;
    }

    fn process(
        state: &mut Self::DspState,
        params: &Self::Params,
        buffer: &mut AudioBuffer,
        events: &EventList,
        _context: &mut ProcessContext,
    ) -> ProcessStatus {
        let frames = buffer.num_samples();
        let cutoff = f64::from(params.filter_cutoff.value())
            .min(state.sample_rate / 2.0)
            .max(f64::MIN_POSITIVE);
        let _ = state.engine.set_filter_cutoff(cutoff);
        let _ = state.engine.set_envelope_parameters(EnvelopeParameters {
            attack: f64::from(params.attack.value()),
            decay: f64::from(params.decay.value()),
            sustain: f64::from(params.sustain.value()),
            release: f64::from(params.release.value()),
        });
        state.engine.set_waveform(match params.waveform.index() {
            0 => Waveform::Sine,
            _ => Waveform::Triangle,
        });

        // Truce's standalone runner translates its QWERTY piano directly into
        // MIDI. This bitmask is for the editor's own keyboard and mouse piano.
        let requested_mask = params.note_state.pressed();
        let changed_notes = requested_mask ^ state.ui_note_mask;
        for index in 0..KEY_COUNT {
            let bit = 1_u16 << index;
            if changed_notes & bit == 0 {
                continue;
            }
            let note = FIRST_NOTE + index as u8;
            if requested_mask & bit != 0 {
                let _ = state.engine.note_on(note, 1.0);
            } else {
                state.engine.note_off(note);
            }
        }
        state.ui_note_mask = requested_mask;

        state.engine.begin_block(frames);
        let mut next_event = 0;
        let output_channels = buffer.num_output_channels();
        for sample_index in 0..frames {
            while let Some(event) = events.get(next_event) {
                if event.sample_offset as usize > sample_index {
                    break;
                }
                match &event.body {
                    EventBody::NoteOn { note, velocity, .. } => {
                        let _ = state.engine.note_on(*note, f64::from(*velocity) / 127.0);
                    }
                    EventBody::NoteOff { note, .. } => state.engine.note_off(*note),
                    _ => {}
                }
                next_event += 1;
            }

            let mono_sample = state.engine.render_sample(f64::from(params.volume.read()));
            for channel in 0..output_channels {
                buffer.output(channel)[sample_index] = mono_sample;
            }
        }
        state.engine.finish_block();

        let mut active_mask = 0_u16;
        for note in state.engine.active_notes() {
            if (FIRST_NOTE..=FIRST_NOTE + (KEY_COUNT as u8 - 1)).contains(&note) {
                active_mask |= 1_u16 << (note - FIRST_NOTE);
            }
        }
        params.note_state.set_active(active_mask);

        if state.engine.is_silent() {
            ProcessStatus::Tail(0)
        } else {
            ProcessStatus::Normal
        }
    }

    fn editor(params: Arc<Self::Params>) -> Box<dyn Editor> {
        EguiEditor::with_ui(
            params,
            (900, 720),
            editor::HoshiyomiEditor::default(),
        )
        .with_visuals(editor::hoshiyomi_visuals())
        .resizable(true)
        .min_size((760, 650))
        .into_editor()
    }
}

truce::plugin! {
    logic: Hoshiyomi,
    params: HoshiyomiParams,
}

truce::enable_rt_paranoid!();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_metadata_and_parameters_are_valid() {
        truce_test::assert_valid_info::<Plugin>();
        truce_test::assert_param_defaults_match::<Plugin>();
        truce_test::assert_no_duplicate_param_ids::<Plugin>();
        truce_test::assert_bus_config_instrument::<Plugin>();
    }

    #[test]
    fn plugin_has_an_editor_and_round_trips_state() {
        truce_test::assert_has_editor::<Plugin>();
        truce_test::assert_state_round_trip::<Plugin>();
    }

    #[test]
    fn midi_note_renders_audio_and_releases_to_silence() {
        use std::time::Duration;
        use truce_test::{assertions, driver};

        let result = driver!(Plugin)
            .duration(Duration::from_millis(900))
            .script(|script| {
                script.note_on(60, 0.8);
                script.wait_ms(100);
                script.note_off(60);
            })
            .run();
        assertions::assert_nonzero(&result);
        assertions::assert_no_nans(&result);
        assertions::assert_silence_after(&result, Duration::from_millis(700));
    }

    #[test]
    fn midi_processing_does_not_allocate_on_the_audio_thread() {
        use std::time::Duration;
        use truce_test::{assert_no_audio_alloc, driver};

        assert_no_audio_alloc(|| {
            driver!(Plugin)
                .duration(Duration::from_millis(40))
                .script(|script| {
                    script.note_on(60, 0.8);
                    script.note_on(64, 0.8);
                    script.wait_ms(20);
                    script.note_off(60);
                    script.note_off(64);
                })
                .run()
        });
    }
}
