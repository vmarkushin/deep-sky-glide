use anyhow::Result;
use deep_sky_glide::{
    download::{self, Download, Photo, Progress},
    settings::Settings,
};
use eframe::egui;
use std::path::PathBuf;

pub fn open(assets: PathBuf) -> Result<()> {
    let (settings, error) = match Settings::load() {
        Ok(settings) => (settings, None),
        Err(error) => (Settings::default(), Some(format!("{error:#}"))),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([570.0, 530.0])
            .with_min_inner_size([515.0, 490.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Deep Sky Glide Settings",
        options,
        Box::new(move |_| {
            Ok(Box::new(Options {
                assets,
                settings,
                error,
                download: None,
                download_status: String::new(),
                quality: 90,
                photo_picker: None,
            }))
        }),
    )
    .map_err(|error| anyhow::anyhow!("{error}"))
}

struct Options {
    assets: PathBuf,
    settings: Settings,
    error: Option<String>,
    download: Option<Download>,
    download_status: String,
    quality: u8,
    photo_picker: Option<Vec<(Photo, bool)>>,
}

impl Options {
    fn show_photo_picker(&mut self, ctx: &egui::Context) {
        let Some(choices) = &mut self.photo_picker else {
            return;
        };
        let modal = egui::Modal::new(egui::Id::new("nasa_photos")).show(ctx, |ui| {
            ui.set_min_width(425.0);
            ui.heading("Download NASA photos");
            egui::Grid::new("nasa_photo_catalog")
                .striped(true)
                .show(ui, |ui| {
                    for heading in ["Photo / object", "Resolution (px)", "JPEG size"] {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    for (photo, checked) in choices.iter_mut() {
                        ui.allocate_ui_with_layout(
                            egui::vec2(247.0, 34.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.checkbox(checked, &photo.title);
                                ui.small(&photo.object);
                            },
                        );
                        ui.label(format!("{} × {}", photo.width, photo.height));
                        ui.label(download::download_size(photo.bytes));
                        ui.end_row();
                    }
                });
            let selected: Vec<_> = choices.iter().filter(|(_, checked)| *checked).collect();
            let bytes = selected.iter().map(|(photo, _)| photo.bytes).sum();
            ui.label(format!(
                "{} selected · {} total",
                selected.len(),
                download::download_size(bytes)
            ));
            ui.horizontal(|ui| {
                let cancel = ui.button("Cancel").clicked();
                let download = ui
                    .add_enabled(!selected.is_empty(), egui::Button::new("Download selected"))
                    .clicked();
                (
                    cancel,
                    download.then(|| {
                        selected
                            .into_iter()
                            .map(|(photo, _)| photo.id.clone())
                            .collect::<Vec<_>>()
                    }),
                )
            })
            .inner
        });
        if modal.inner.0 || modal.inner.1.is_some() || modal.should_close() {
            self.photo_picker = None;
        }
        if let Some(selected) = modal.inner.1 {
            self.error = None;
            self.download_status.clear();
            match Download::start(self.settings.photo_folder.clone(), self.quality, &selected) {
                Ok(download) => {
                    self.download = Some(download);
                    self.download_status = "Starting NASA download…".into();
                    ctx.request_repaint();
                }
                Err(error) => self.error = Some(format!("{error:#}")),
            }
        }
    }
}

impl eframe::App for Options {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(download) = &mut self.download {
            match download.poll() {
                Ok(Progress::Running(message)) => {
                    self.download_status = message;
                    ctx.request_repaint_after(std::time::Duration::from_millis(300));
                }
                Ok(Progress::Ready(folder)) => {
                    self.download = None;
                    self.settings.photo_folder = Some(folder);
                    self.download_status = "NASA photos are ready. Save to use this folder.".into();
                }
                Ok(Progress::Stopped) => {
                    self.download = None;
                    self.download_status = "Download stopped.".into();
                }
                Err(error) => {
                    self.download = None;
                    self.error = Some(format!("{error:#}"));
                    self.download_status = "Download failed.".into();
                }
            }
        }
        egui::TopBottomPanel::bottom("actions").show(ctx, |ui| {
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(self.download.is_none(), egui::Button::new("Save"))
                    .clicked()
                {
                    match self.settings.save(&self.assets) {
                        Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(error) => self.error = Some(format!("{error:#}")),
                    }
                }
                if ui.button("Cancel").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Playback");
            egui::Grid::new("playback")
                .num_columns(2)
                .spacing([16.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Flight speed (×)");
                    ui.add(
                        egui::DragValue::new(&mut self.settings.speed)
                            .range(0.25..=2.0)
                            .speed(0.01),
                    );
                    ui.end_row();
                    ui.label("Time per photo (seconds)");
                    ui.add(
                        egui::DragValue::new(&mut self.settings.photo_seconds).range(2.0..=3600.0),
                    );
                    ui.end_row();
                    ui.label("Transition (seconds)");
                    ui.add(
                        egui::DragValue::new(&mut self.settings.fade_seconds)
                            .range(0.5..=30.0)
                            .speed(0.1),
                    );
                    ui.end_row();
                    ui.label("Frame rate (fps)");
                    ui.add(
                        egui::DragValue::new(&mut self.settings.frames_per_second)
                            .range(1..=u32::MAX),
                    );
                    ui.end_row();
                });
            ui.separator();
            ui.heading("Photos");
            ui.horizontal(|ui| {
                if let Some(download) = &mut self.download {
                    if ui.button("Stop Download").clicked() {
                        download.stop();
                    }
                } else {
                    if ui.button("Download from NASA…").clicked() {
                        match download::catalog() {
                            Ok(photos) => {
                                self.photo_picker =
                                    Some(photos.into_iter().map(|photo| (photo, false)).collect());
                            }
                            Err(error) => self.error = Some(format!("{error:#}")),
                        }
                    }
                    ui.label("JPEG quality (%)");
                    ui.add(egui::DragValue::new(&mut self.quality).range(0..=100));
                }
            });
            if self.download_status.is_empty() {
                ui.label("Choose NASA images to download and prepare as tiled TIFFs.");
            } else {
                ui.label(&self.download_status);
            }
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.settings.photo_folder.is_some(), "Folder")
                    .clicked()
                {
                    self.settings
                        .photo_folder
                        .get_or_insert_with(|| Settings::library().unwrap_or_default());
                }
                if ui
                    .selectable_label(self.settings.photo_folder.is_none(), "Playlist")
                    .clicked()
                {
                    self.settings.photo_folder = None;
                }
            });
            if let Some(folder) = &mut self.settings.photo_folder {
                let mut path = folder.to_string_lossy().into_owned();
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::TextEdit::singleline(&mut path).hint_text("Photo folder"))
                        .changed()
                    {
                        *folder = path.into();
                    }
                    if ui.button("Choose Folder…").clicked()
                        && let Some(selected) =
                            rfd::FileDialog::new().set_directory(&*folder).pick_folder()
                    {
                        *folder = selected;
                    }
                });
                ui.label("TIFF photos in the folder play in filename order.");
                return;
            }
            ui.horizontal(|ui| {
                if ui.button("Add Photos…").clicked() {
                    let mut picker = rfd::FileDialog::new().add_filter("TIFF", &["tif", "tiff"]);
                    if let Some(folder) = Settings::library().filter(|folder| folder.is_dir()) {
                        picker = picker.set_directory(folder);
                    }
                    for photo in picker.pick_files().unwrap_or_default() {
                        if !self.settings.photos.contains(&photo) {
                            self.settings.photos.push(photo);
                        }
                    }
                }
                if ui.button("Add Path").clicked() {
                    self.settings.photos.push(PathBuf::new());
                }
                if ui.button("Use Demo Photos").clicked() {
                    self.settings.photos = Settings::default().photos;
                }
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                let count = self.settings.photos.len();
                let mut remove = None;
                let mut swap = None;
                for (index, photo) in self.settings.photos.iter_mut().enumerate() {
                    ui.push_id(index, |ui| {
                        ui.horizontal(|ui| {
                            let mut path = photo.to_string_lossy().into_owned();
                            let width = (ui.available_width() - 110.0).max(160.0);
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut path)
                                        .desired_width(width)
                                        .hint_text("TIFF file path"),
                                )
                                .changed()
                            {
                                *photo = path.into();
                            }
                            if ui
                                .add_enabled(index > 0, egui::Button::new("↑"))
                                .on_hover_text("Move up")
                                .clicked()
                            {
                                swap = Some((index, index - 1));
                            }
                            if ui
                                .add_enabled(index + 1 < count, egui::Button::new("↓"))
                                .on_hover_text("Move down")
                                .clicked()
                            {
                                swap = Some((index, index + 1));
                            }
                            if ui.button("Remove").clicked() {
                                remove = Some(index);
                            }
                        });
                    });
                }
                if let Some((a, b)) = swap {
                    self.settings.photos.swap(a, b);
                }
                if let Some(index) = remove {
                    self.settings.photos.remove(index);
                }
            });
        });
        self.show_photo_picker(ctx);
    }
}
