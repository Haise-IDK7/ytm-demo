#![cfg(target_os = "android")]

use android_activity::AndroidApp;
use eframe::egui;
use fluent_templates::Loader;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player, Source, source::SineWave};
use std::time::{Duration, Instant};

fluent_templates::static_loader! {
    static LOCALES = {
        locales: "../../locales",
        fallback_language: "en-US",
    };
}
macro_rules! tr {
    ($id:literal) => {
        LOCALES.lookup(&fluent_templates::langid!("en-US"), $id)
    };
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("YtmAndroidProbe"),
    );
    log::info!("PROBE_NATIVE_ENTRY");
    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    if let Err(error) = eframe::run_native(
        "ytm-rs",
        options,
        Box::new(|_| Ok(Box::new(Probe::default()))),
    ) {
        log::error!("PROBE_EFRAME_ERROR: {error}");
    }
}

struct Tone {
    // Dropping the sink stops the device; keep it for the full test.
    _sink: MixerDeviceSink,
    player: Player,
    started: Instant,
}

#[derive(Default)]
struct Probe {
    first_frame: bool,
    query: String,
    tone: Option<Tone>,
    result: Option<bool>,
}

impl Probe {
    fn start_tone(&mut self) {
        self.result = None;
        match DeviceSinkBuilder::open_default_sink() {
            Ok(sink) => {
                let player = Player::connect_new(sink.mixer());
                player.append(
                    SineWave::new(440.0)
                        .take_duration(Duration::from_millis(750))
                        .amplify(0.08),
                );
                self.tone = Some(Tone { _sink: sink, player, started: Instant::now() });
                log::info!("PROBE_AUDIO_QUEUED");
            }
            Err(error) => {
                log::error!("PROBE_AUDIO_ERROR: {error}");
                self.result = Some(false);
            }
        }
    }
}

impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.first_frame {
            self.first_frame = true;
            log::info!("PROBE_UI_FRAME");
        }
        ui.heading(tr!("android-probe-title"));
        ui.label(tr!("android-probe-description"));
        ui.add_space(16.0);
        if ui.add(egui::TextEdit::singleline(&mut self.query)
            .hint_text(tr!("android-probe-search"))).changed()
        {
            log::info!("PROBE_IME_CHANGED");
        }
        ui.add_space(16.0);
        if ui.add_enabled(self.tone.is_none(),
            egui::Button::new(tr!("android-probe-tone")).min_size(egui::vec2(48.0, 48.0))
        ).clicked() {
            self.start_tone();
        }
        if let Some(tone) = &self.tone {
            if tone.player.empty() || tone.started.elapsed() > Duration::from_secs(5) {
                let drained = tone.player.empty();
                log::info!("PROBE_AUDIO_DRAINED={drained}");
                self.result = Some(drained);
                self.tone = None;
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(50));
            }
        }
        if let Some(drained) = self.result {
            ui.label(if drained {
                tr!("android-probe-tone-drained")
            } else {
                tr!("android-probe-tone-error")
            });
        }
    }
}
