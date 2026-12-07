use nih_plug::prelude::*;
use std::num::NonZeroU32;
use std::sync::Arc;

struct Soundbird {
    params: Arc<SoundbirdParams>,
}

#[derive(Params)]
struct SoundbirdParams {
    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for Soundbird {
    fn default() -> Self {
        Self {
            params: Arc::new(SoundbirdParams::default()),
        }
    }
}

impl Default for SoundbirdParams {
    fn default() -> Self {
        Self {
            gain: FloatParam::new(
                "Gain",
                util::db_to_gain(0.0),
                FloatRange::Skewed {
                    min: util::db_to_gain(-30.0),
                    max: util::db_to_gain(30.0),
                    factor: FloatRange::gain_skew_factor(-30.0, 30.0),
                },
            )
            .with_smoother(SmoothingStyle::Logarithmic(50.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_gain_to_db(2))
            .with_string_to_value(formatters::s2v_f32_gain_to_db()),
        }
    }
}

impl Plugin for Soundbird {
    const NAME: &'static str = "Soundbird";
    const VENDOR: &'static str = "AnEntrypoint";
    const URL: &'static str = "https://github.com/AnEntrypoint/soundbird";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        for channel_samples in buffer.iter_samples() {
            let gain = self.params.gain.smoothed.next();
            for sample in channel_samples {
                *sample = 0.0 * gain;
            }
        }
        ProcessStatus::Normal
    }
}

impl ClapPlugin for Soundbird {
    const CLAP_ID: &'static str = "com.anentrypoint.soundbird";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Host for HTML instruments");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Instrument, ClapFeature::Stereo];
}

impl Vst3Plugin for Soundbird {
    const VST3_CLASS_ID: [u8; 16] = *b"SoundbirdHTMLv00";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(Soundbird);
nih_export_vst3!(Soundbird);
