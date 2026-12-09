use std::io::Cursor;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use crate::innertube;
use eframe::egui;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

#[derive(Default)]
pub(super) struct Home {
    id: String,
    loading: Option<Receiver<anyhow::Result<Vec<u8>>>>,
    playback: Option<(Player, MixerDeviceSink)>,
    error: bool,
    reported_progress: bool,
}

async fn load(id: &str) -> anyhow::Result<Vec<u8>> {
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()?;
    let page = http
        .get("https://music.youtube.com/")
        .header("User-Agent", innertube::UA)
        .send()
        .await?
        .error_for_status()?;
    let cookie = page
        .headers()
        .get_all("set-cookie")
        .iter()
        .find_map(|header| {
            header
                .to_str()
                .ok()?
                .strip_prefix("__Secure-YEC=")?
                .split(';')
                .next()
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        });
    let visitor = match cookie {
        Some(value) => value,
        None => {
            let html = page.text().await?;
            html.split_once("\"VISITOR_DATA\":\"")
                .and_then(|(_, tail)| tail.split('"').next())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| anyhow::anyhow!("missing visitor data"))?
                .to_owned()
        }
    };
    let stream = innertube::audio_stream(&http, id, &visitor, innertube::Want::Aac).await?;
    const MAX_BYTES: u64 = 48 * 1024 * 1024;
    anyhow::ensure!(
        (1..=MAX_BYTES).contains(&stream.size),
        "unsupported track size"
    );
    let mut bytes = Vec::with_capacity(stream.size as usize);
    // The desktop file reader also requests bounded ranges from googlevideo.
    while (bytes.len() as u64) < stream.size {
        let start = bytes.len() as u64;
        let end = (start + 1024 * 1024).min(stream.size);
        let url = format!("{}&range={start}-{}", stream.url, end - 1);
        let mut part = http
            .get(url)
            .header("User-Agent", innertube::UA)
            .send()
            .await?
            .error_for_status()?;
        while let Some(chunk) = part.chunk().await? {
            anyhow::ensure!(
                bytes.len() + chunk.len() <= end as usize,
                "unexpected range length"
            );
            bytes.extend_from_slice(&chunk);
        }
        anyhow::ensure!(bytes.len() == end as usize, "incomplete track range");
    }
    Ok(bytes)
}

fn play(bytes: Vec<u8>) -> anyhow::Result<(Player, MixerDeviceSink)> {
    let device = DeviceSinkBuilder::open_default_sink()?;
    let player = Player::connect_new(device.mixer());
    player.append(Decoder::try_from(Cursor::new(bytes))?);
    Ok((player, device))
}

impl Home {
    pub(super) fn ui(&mut self, ui: &mut egui::Ui) {
        if let Some(result) = self.loading.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.loading = None;
            match result.and_then(play) {
                Ok(output) => {
                    self.playback = Some(output);
                    self.reported_progress = false;
                }
                Err(_) => {
                    self.error = true;
                    log::warn!("GUEST_PLAY_FAILED");
                }
            }
        }
        if let Some((player, _)) = &self.playback {
            if !self.reported_progress && player.get_pos() >= Duration::from_secs(1) {
                log::info!("GUEST_PLAYER_ADVANCED");
                self.reported_progress = true;
            }
            if !self.reported_progress {
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            }
        }
        ui.vertical(|ui| {
            ui.heading(tr!("settings-home"));
            ui.label(tr!("android-track-id"));
            let field = ui.text_edit_singleline(&mut self.id);
            if field.gained_focus() {
                log::info!("GUEST_FIELD_FOCUSED");
            }
            let id = self.id.trim();
            let valid = id.len() == 11
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
            if field.changed() && valid {
                log::info!("GUEST_ID_READY");
            }
            if ui
                .add_enabled(
                    valid && self.loading.is_none(),
                    egui::Button::new(tr!("recognize-play")),
                )
                .clicked()
            {
                self.playback = None;
                self.error = false;
                let (tx, rx) = mpsc::channel();
                self.loading = Some(rx);
                let id = id.to_owned();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let result = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(anyhow::Error::from)
                        .and_then(|rt| rt.block_on(load(&id)));
                    let _ = tx.send(result);
                    ctx.request_repaint();
                });
            }
            if self.loading.is_some() {
                ui.spinner();
            }
            if self.error {
                ui.label(tr!("android-play-failed"));
            }
            if self.playback.is_some() && ui.button(tr!("android-stop")).clicked() {
                self.playback = None;
            }
        });
    }
}
