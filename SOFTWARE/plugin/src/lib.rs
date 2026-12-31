// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Ward-Beck M404 Hi-Lo Pass Equalizer (1968).
//!
//! `dsp`, the DSP (Digital Signal Processing) part, is the signal path on its own (used by the Ward-Beck
//! Audio Tap). With the default feature `vst` this crate is also a full VST3 (Virtual Studio Technology 3) /
//! CLAP (CLever Audio Plug-in) plugin whose editor is the M404A escutcheon (drawing 404-04-010).

pub mod dsp;
pub mod filter;

#[cfg(feature = "vst")]
mod editor;
#[cfg(feature = "vst")]
pub use plugin::*;

#[cfg(feature = "vst")]
mod plugin {
    use crate::dsp::{Mode, Settings, HF_HZ, LF_HZ, M404};
    use nih_plug::prelude::*;
    use std::sync::Arc;

    fn frequency_text(frequency: f32) -> String {
        if frequency == 0.0 {
            "OFF".into()
        } else if frequency >= 1000.0 {
            format!("{} kHz", frequency / 1000.0)
        } else {
            format!("{frequency} Hz")
        }
    }

    #[derive(Enum, Debug, PartialEq, Clone, Copy)]
    pub enum Selector {
        #[name = "HI"]
        Hi,
        #[name = "HI & LO"]
        Both,
        #[name = "LO"]
        Lo,
    }

    #[derive(Params)]
    pub struct Params404 {
        #[persist = "editor-state"]
        pub editor_state: Arc<wbs_panel::nih_plug_egui::EguiState>,
        #[id = "eq_on"]
        pub equalizer_on: BoolParam,
        #[id = "mode"]
        pub mode: EnumParam<Selector>,
        #[id = "hf"]
        pub high: IntParam,
        #[id = "lf"]
        pub low: IntParam,
    }

    impl Default for Params404 {
        fn default() -> Self {
            let defaults = Settings::default();
            Params404 {
                editor_state: crate::editor::default_state(),
                equalizer_on: BoolParam::new("EQUALIZER ON", defaults.eq_on),
                mode: EnumParam::new("HI / LO", Selector::Both),
                high: IntParam::new("HF CUT", defaults.hf as i32, IntRange::Linear { min: 0, max: 10 })
                    .with_value_to_string(Arc::new(|step| frequency_text(HF_HZ[step.clamp(0, 10) as usize]))),
                low: IntParam::new("LF CUT", defaults.lf as i32, IntRange::Linear { min: 0, max: 10 })
                    .with_value_to_string(Arc::new(|step| frequency_text(LF_HZ[step.clamp(0, 10) as usize]))),
            }
        }
    }

    impl Params404 {
        pub fn settings(&self) -> Settings {
            Settings {
                eq_on: self.equalizer_on.value(),
                mode: match self.mode.value() {
                    Selector::Hi => Mode::Hi,
                    Selector::Both => Mode::Both,
                    Selector::Lo => Mode::Lo,
                },
                hf: self.high.value() as usize,
                lf: self.low.value() as usize,
            }
        }

        /// The same settings from plain parameter values looked up by parameter id (a switch is 0 or 1, a stepped or listed
        /// value is its index): how a host outside nih-plug (the Pro Tools build) drives the signal path.
        pub fn settings_from(value_of: &dyn Fn(&str) -> f32) -> Settings {
            Settings {
                eq_on: (value_of("eq_on") > 0.5),
                mode: match <Selector as Enum>::from_index(value_of("mode").round() as usize) {
                    Selector::Hi => Mode::Hi,
                    Selector::Both => Mode::Both,
                    Selector::Lo => Mode::Lo,
                },
                hf: (value_of("hf").round() as i32) as usize,
                lf: (value_of("lf").round() as i32) as usize,
            }
        }
    }

    /// Starts one check-in with the Audio Tap: module, name, format and version. It lasts until what it gives is dropped.
    /// Why: the tests put a stand-in here, because the real one posts to the Tap a person may be using.
    type StartCheckIn = fn(&str, &str, &str, &str) -> Box<dyn Send>;

    fn start_check_in(model: &str, name: &str, format: &str, version: &str) -> Box<dyn Send> {
        Box::new(wbs_panel::CheckIn::start(model, name, format, version))
    }

    pub struct Plugin {
        params: Arc<Params404>,
        dsp: M404,
        /// The check-in with the Audio Tap on this computer (None until the host first initialises the plug-in).
        check_in: Option<Box<dyn Send>>,
        start_check_in: StartCheckIn,
    }

    impl Default for Plugin {
        fn default() -> Self {
            Plugin { params: Arc::new(Params404::default()), dsp: M404::new(48000.0), check_in: None, start_check_in }
        }
    }

    impl nih_plug::prelude::Plugin for Plugin {
        const NAME: &'static str = "WBS M404 Hi-Lo Pass Equalizer";
        const VENDOR: &'static str = "Ward-Beck Systems";
        const URL: &'static str = "https://ward-beck.ca";
        const EMAIL: &'static str = "info@ward-beck.ca";
        const VERSION: &'static str = env!("CARGO_PKG_VERSION");

        const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
            AudioIOLayout { main_input_channels: NonZeroU32::new(2), main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() },
            AudioIOLayout { main_input_channels: NonZeroU32::new(1), main_output_channels: NonZeroU32::new(1), ..AudioIOLayout::const_default() },
        ];
        const SAMPLE_ACCURATE_AUTOMATION: bool = false;
        type SysExMessage = ();
        type BackgroundTask = ();

        fn params(&self) -> Arc<dyn Params> {
            self.params.clone()
        }

        fn editor(&mut self, _executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
            crate::editor::create(self.params.clone())
        }

        fn initialize(&mut self, _layout: &AudioIOLayout, configuration: &BufferConfig, context: &mut impl InitContext<Self>) -> bool {
            // once for each instance: a plug-in running in a DAW (Digital Audio Workstation) checks in with the local
            // Audio Tap, so that the Tap can list it (the posts run on their own thread, never the audio thread)
            if self.check_in.is_none() {
                self.check_in = Some((self.start_check_in)("M404", "Hi-Lo Pass Equalizer", wbs_panel::format_of(context.plugin_api()), Self::VERSION));
            }
            self.dsp.set_sample_rate(configuration.sample_rate);
            true
        }

        fn reset(&mut self) {
            self.dsp.reset();
        }

        fn process(&mut self, buffer: &mut Buffer, _auxiliary: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
            self.dsp.set(self.params.settings());
            self.dsp.process(buffer.as_slice());
            ProcessStatus::Normal
        }
    }

    impl ClapPlugin for Plugin {
        const CLAP_ID: &'static str = "ca.ward-beck.m404";
        const CLAP_DESCRIPTION: Option<&'static str> = Some("Ward-Beck M404 Hi-Lo Pass Equalizer (1968): 10-step LF and HF cuts, 18 dB/octave");
        const CLAP_MANUAL_URL: Option<&'static str> = Some("https://wardbecksystems.github.io/WBSps.ca/PAGES/M404.html");
        const CLAP_SUPPORT_URL: Option<&'static str> = None;
        const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono, ClapFeature::Filter];
    }

    impl Vst3Plugin for Plugin {
        const VST3_CLASS_ID: [u8; 16] = *b"WBS-M404-HiLoEq1";
        const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Filter, Vst3SubCategory::Eq];
    }

    #[cfg(test)]
    mod settings_from_tests {
        use super::*;

        #[test]
        fn settings_from_matches_settings() {
            let parameters = Params404::default();
            let map = parameters.param_map();
            let value_of = |id: &str| {
                let (_, pointer, _) = map.iter().find(|(name, _, _)| name == id).expect(id);
                unsafe { pointer.unmodulated_plain_value() }
            };
            assert_eq!(format!("{:?}", Params404::settings_from(&value_of)), format!("{:?}", parameters.settings()));
        }
    }

    #[cfg(test)]
    mod check_in_tests {
        use super::*;
        use std::cell::{Cell, RefCell};
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        thread_local! {
            /// What the stand-in was told, in order. Each test has a thread, and so a list, of its own.
            static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        }

        /// Stands where the check-in stands. Dropping it is the stop.
        struct StandIn;

        impl Drop for StandIn {
            fn drop(&mut self) {
                HEARD.with_borrow_mut(|heard| heard.push("stop".into()));
            }
        }

        fn start_stand_in(model: &str, name: &str, format: &str, version: &str) -> Box<dyn Send> {
            HEARD.with_borrow_mut(|heard| heard.push(format!("start: {model}, {name}, {format}, {version}")));
            Box::new(StandIn)
        }

        /// The host, as far as `initialize` asks.
        struct Host;

        impl InitContext<Plugin> for Host {
            fn plugin_api(&self) -> PluginApi {
                PluginApi::Clap
            }
            fn execute(&self, _task: ()) {}
            fn set_latency_samples(&self, _samples: u32) {}
            fn set_current_voice_capacity(&self, _capacity: u32) {}
        }

        #[test]
        fn checks_in_once_from_first_initialise_to_removal() {
            let heard = || HEARD.with_borrow(|heard| heard.clone());
            let mut plugin = Plugin { start_check_in: start_stand_in, ..Plugin::default() };
            assert!(heard().is_empty(), "a plug-in the host only looks at does not check in");
            // a host initialises an instance again at each change of sample rate or block size
            for sample_rate in [44100.0, 48000.0, 96000.0] {
                let configuration = BufferConfig { sample_rate, min_buffer_size: None, max_buffer_size: 512, process_mode: ProcessMode::Realtime };
                assert!(nih_plug::prelude::Plugin::initialize(&mut plugin, &AudioIOLayout::const_default(), &configuration, &mut Host));
                nih_plug::prelude::Plugin::reset(&mut plugin);
            }
            let started = format!("start: M404, Hi-Lo Pass Equalizer, CLAP, {}", env!("CARGO_PKG_VERSION"));
            assert_eq!(heard(), [started.clone()]);
            drop(plugin);
            assert_eq!(heard(), [started, "stop".into()]);
        }

        thread_local! {
            /// The port of the stand-in Tap of the test that runs on this thread.
            static STAND_IN_TAP_PORT: Cell<u16> = const { Cell::new(0) };
        }

        /// The real check-in, sent to the stand-in Tap in place of the Tap a person may be using.
        fn start_to_stand_in_tap(model: &str, name: &str, format: &str, version: &str) -> Box<dyn Send> {
            Box::new(wbs_panel::CheckIn::start_to(STAND_IN_TAP_PORT.get(), model, name, format, version))
        }

        /// Takes the connections that wait at the stand-in Tap, for at most `patience` when none waits yet, and answers
        /// each as the Tap does. Gives the requests.
        fn requests_waiting(tap: &TcpListener, patience: Duration) -> Vec<String> {
            let (deadline, mut requests) = (Instant::now() + patience, Vec::new());
            loop {
                match tap.accept() {
                    Ok((mut stream, _)) => {
                        stream.set_nonblocking(false).unwrap();
                        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                        let (mut received, mut chunk) = (Vec::new(), [0u8; 1024]);
                        while received.last() != Some(&b'}') {
                            let length = stream.read(&mut chunk).unwrap();
                            assert!(length > 0, "the check-in closed before its body ended");
                            received.extend_from_slice(&chunk[..length]);
                        }
                        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").unwrap();
                        requests.push(String::from_utf8(received).unwrap());
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        if !requests.is_empty() || Instant::now() >= deadline {
                            return requests;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("the stand-in Tap could not accept: {error}"),
                }
            }
        }

        #[test]
        fn checks_in_with_stand_in_tap_once_and_stops_at_removal() {
            // end to end: the plug-in, the real check-in thread and its real request, with a listener on a port of this
            // test's own standing where the Audio Tap stands
            let tap = TcpListener::bind("127.0.0.1:0").unwrap();
            tap.set_nonblocking(true).unwrap();
            STAND_IN_TAP_PORT.set(tap.local_addr().unwrap().port());
            let mut plugin = Plugin { start_check_in: start_to_stand_in_tap, ..Plugin::default() };
            for sample_rate in [44100.0, 48000.0, 96000.0] {
                let configuration = BufferConfig { sample_rate, min_buffer_size: None, max_buffer_size: 512, process_mode: ProcessMode::Realtime };
                assert!(nih_plug::prelude::Plugin::initialize(&mut plugin, &AudioIOLayout::const_default(), &configuration, &mut Host));
            }
            let requests = requests_waiting(&tap, Duration::from_secs(5));
            assert_eq!(requests.len(), 1, "three starts by the host give one check-in: {requests:?}");
            assert!(requests[0].starts_with("POST /api/daw HTTP/1.1\r\n"), "{requests:?}");
            let version = format!("\"version\":\"{}\"", env!("CARGO_PKG_VERSION"));
            for field in ["\"model\":\"M404\"", "\"name\":\"HI-LO PASS EQUALIZER\"", "\"format\":\"CLAP\"", version.as_str()] {
                assert!(requests[0].contains(field), "{field} is not in {requests:?}");
            }
            // removal stops the check-in: the drop waits for its thread, so nothing is on its way after it
            let removal_started = Instant::now();
            drop(plugin);
            assert!(removal_started.elapsed() < Duration::from_secs(5), "removal waited for the 30-second check-in");
            assert_eq!(requests_waiting(&tap, Duration::from_millis(50)), Vec::<String>::new(), "a check-in after removal");
        }
    }

    nih_export_clap!(Plugin);
    nih_export_vst3!(Plugin);
}
