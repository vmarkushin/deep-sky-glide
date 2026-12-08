use crate::{
    diagnostics::Diagnostics,
    motion::{Glide, Rect},
    renderer::{Layer, Renderer},
    settings::Settings,
    tiles::{Loader, Photo, Request},
};
use anyhow::{Context, Result};
use std::{
    path::Path,
    sync::{Arc, mpsc::TryRecvError},
    time::Instant,
};
use wgpu::rwh::{HasDisplayHandle, HasWindowHandle};

struct Track {
    id: u64,
    photo: usize,
    glide: Glide,
    layer: Option<Layer>,
    overview: Option<Layer>,
}

impl Track {
    fn new(id: u64, photo: usize, photos: &[Photo], screen: [f64; 2]) -> Self {
        Self {
            id,
            photo,
            glide: Glide::new(photos[photo].size, screen, id),
            layer: None,
            overview: None,
        }
    }

    fn viewport(&self, photos: &[Photo], screen: [f64; 2]) -> Rect {
        viewport(self.glide, photos[self.photo].size, screen)
    }

    fn layer_for(&self, view: Rect) -> Option<&Layer> {
        self.layer
            .as_ref()
            .filter(|layer| layer.bounds.contains(view))
            .or(self.overview.as_ref())
    }

    fn advance(&mut self, photos: &[Photo], screen: [f64; 2], elapsed: f64, speed: f64) {
        let image = photos[self.photo].size;
        let next = self.glide.advance(image, screen, elapsed, speed);
        if self.layer_for(viewport(next, image, screen)).is_some() {
            self.glide = next;
        }
    }
}

fn viewport(glide: Glide, image: [f64; 2], screen: [f64; 2]) -> Rect {
    let mut rect = glide.camera(image, screen).viewport(screen);
    for (i, edge) in image.into_iter().enumerate() {
        rect.origin[i] = rect.origin[i].clamp(0.0, (edge - rect.size[i]).max(0.0));
    }
    rect
}

#[derive(Default)]
struct Timing {
    hold: f64,
    fade: Option<f64>,
}

impl Timing {
    fn opacity(&self, fade_seconds: f64) -> f32 {
        let t = (self.fade.unwrap_or(0.0) / fade_seconds).clamp(0.0, 1.0);
        (t * t * (3.0 - 2.0 * t)) as f32
    }

    fn advance(
        &mut self,
        dt: f64,
        current_ready: bool,
        next_ready: bool,
        settings: &Settings,
    ) -> bool {
        if !current_ready {
            return false;
        }
        self.hold += dt;
        if let Some(fade) = &mut self.fade {
            *fade += dt;
            if *fade >= settings.fade_seconds {
                *self = Self::default();
                return true;
            }
        } else if self.hold >= settings.photo_seconds && next_ready {
            self.fade = Some(0.0);
        }
        false
    }
}

pub struct Player {
    renderer: Renderer,
    settings: Settings,
    photos: Vec<Photo>,
    loader: Loader,
    active: Track,
    incoming: Option<Track>,
    next_id: u64,
    busy: bool,
    screen: [f64; 2],
    timing: Timing,
    last: Instant,
    paused: bool,
    diagnostics: Option<Diagnostics>,
}

impl Player {
    pub fn window(
        window: Arc<impl HasWindowHandle + HasDisplayHandle + Send + Sync + 'static>,
        pixels: [u32; 2],
        points: [f64; 2],
        assets: &Path,
        settings: Settings,
    ) -> Result<Self> {
        Self::new(Renderer::window(window, pixels)?, points, assets, settings)
    }

    #[cfg(target_os = "macos")]
    pub(crate) unsafe fn appkit(
        view: std::ptr::NonNull<std::ffi::c_void>,
        pixels: [u32; 2],
        points: [f64; 2],
        assets: &Path,
        settings: Settings,
    ) -> Result<Self> {
        Self::new(
            unsafe { Renderer::appkit(view, pixels)? },
            points,
            assets,
            settings,
        )
    }

    fn new(
        renderer: Renderer,
        screen: [f64; 2],
        assets: &Path,
        settings: Settings,
    ) -> Result<Self> {
        let paths = settings.paths(assets)?;
        let photos = paths
            .iter()
            .map(|path| Photo::open(path.clone()))
            .collect::<Result<Vec<_>>>()?;
        let loader = Loader::start(photos.iter().map(|p| p.path.clone()).collect())?;
        let active = Track::new(0, 0, &photos, screen);
        Ok(Self {
            renderer,
            settings,
            photos,
            loader,
            active,
            incoming: None,
            next_id: 1,
            busy: false,
            screen,
            timing: Timing::default(),
            last: Instant::now(),
            paused: false,
            diagnostics: Diagnostics::enabled(),
        })
    }

    pub fn resize(&mut self, pixels: [u32; 2], screen: [f64; 2]) {
        if pixels.contains(&0) {
            return;
        }
        self.screen = screen;
        self.renderer.resize(pixels);
    }

    pub fn next_photo(&mut self) {
        if self.photos.len() > 1 && self.timing.fade.is_none() {
            self.timing.hold = self.settings.photo_seconds;
            self.prepare_next();
        }
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    fn prepare_next(&mut self) {
        if self.incoming.is_some() {
            return;
        }
        let photo = (self.active.photo + 1) % self.photos.len();
        self.incoming = Some(Track::new(self.next_id, photo, &self.photos, self.screen));
        self.next_id += 1;
    }

    fn accept_texture(&mut self) -> Result<()> {
        let (request, result) = match self.loader.reply.try_recv() {
            Ok(reply) => reply,
            Err(TryRecvError::Empty) => return Ok(()),
            Err(TryRecvError::Disconnected) => anyhow::bail!("The photo loader stopped"),
        };
        self.busy = false;
        let track = if request.track == self.active.id {
            Some(&mut self.active)
        } else {
            self.incoming.as_mut().filter(|p| p.id == request.track)
        };
        if let Some(track) = track {
            let atlas = result.with_context(|| {
                format!("Cannot read {}", self.photos[track.photo].path.display())
            })?;
            if request.overview {
                track.overview = Some(self.renderer.upload(atlas));
            } else if atlas
                .layout
                .bounds
                .contains(track.viewport(&self.photos, self.screen))
            {
                track.layer = Some(self.renderer.upload(atlas));
            }
        }
        Ok(())
    }

    fn wanted(&self, track: &Track) -> Result<Option<Request>> {
        let photo = &self.photos[track.photo];
        if track.overview.is_none()
            && let Some(layout) = photo.overview()
        {
            return Ok(Some(Request {
                track: track.id,
                photo: track.photo,
                layout,
                overview: true,
            }));
        }
        let visible = track.viewport(&self.photos, self.screen);
        let ahead = track
            .glide
            .advance(photo.size, self.screen, 3.0, self.settings.speed);
        let predicted = visible.union(viewport(ahead, photo.size, self.screen));
        let level = track.layer.as_ref().map(|l| l.level);
        let layout = photo.layout(predicted, self.screen, level)?;
        if track
            .layer
            .as_ref()
            .is_some_and(|l| l.level == layout.level && l.bounds.contains(predicted))
        {
            return Ok(None);
        }
        Ok(Some(Request {
            track: track.id,
            photo: track.photo,
            layout,
            overview: false,
        }))
    }

    fn refill(&mut self) -> Result<()> {
        if self.busy {
            return Ok(());
        }
        let mut request = self.wanted(&self.active)?;
        if request.is_none()
            && let Some(next) = &self.incoming
        {
            request = self.wanted(next)?;
        }
        if let Some(request) = request {
            self.loader.send(request)?;
            self.busy = true;
        }
        Ok(())
    }

    pub fn frame(&mut self) -> Result<()> {
        let now = Instant::now();
        let gap = now.duration_since(self.last);
        let dt = gap.as_secs_f64().min(0.1);
        self.last = now;
        self.accept_texture()?;
        if !self.paused {
            self.active
                .advance(&self.photos, self.screen, dt, self.settings.speed);
            if self.photos.len() > 1 && self.timing.hold + 2.0 >= self.settings.photo_seconds {
                self.prepare_next();
            }
            if let Some(next) = &mut self.incoming {
                let next_ready = next.layer.is_some();
                if self.timing.fade.is_some() {
                    next.advance(&self.photos, self.screen, dt, self.settings.speed);
                }
                if self
                    .timing
                    .advance(dt, self.active.layer.is_some(), next_ready, &self.settings)
                {
                    self.active = self.incoming.take().context("Missing transition target")?;
                }
            } else {
                self.timing
                    .advance(dt, self.active.layer.is_some(), false, &self.settings);
            }
        }
        self.refill()?;
        let mut layers = Vec::with_capacity(2);
        let view = self.active.viewport(&self.photos, self.screen);
        if let Some(layer) = self.active.layer_for(view) {
            layers.push((layer, view, 1.0));
        }
        if self.timing.fade.is_some()
            && let Some(next) = &self.incoming
        {
            let view = next.viewport(&self.photos, self.screen);
            if let Some(layer) = next.layer_for(view) {
                layers.push((layer, view, self.timing.opacity(self.settings.fade_seconds)));
            }
        }
        let presented = self.renderer.draw(&layers)?;
        if let Some(diagnostics) = &mut self.diagnostics {
            let overview = layers.first().is_some_and(|(layer, _, _)| {
                self.active
                    .overview
                    .as_ref()
                    .is_some_and(|overview| std::ptr::eq(*layer, overview))
            });
            diagnostics.frame(gap, now.elapsed(), overview, layers.is_empty(), presented);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_waits_for_decoding_and_completes_monotonically() {
        let settings = Settings {
            photo_seconds: 2.0,
            fade_seconds: 4.0,
            ..Settings::default()
        };
        let mut timing = Timing::default();
        assert!(!timing.advance(10.0, true, false, &settings));
        assert_eq!(timing.opacity(settings.fade_seconds), 0.0);
        assert!(!timing.advance(0.1, true, true, &settings));
        let mut opacity = 0.0;
        for _ in 0..7 {
            assert!(!timing.advance(0.5, true, true, &settings));
            assert!(timing.opacity(settings.fade_seconds) > opacity);
            opacity = timing.opacity(settings.fade_seconds);
        }
        assert!(timing.advance(0.5, true, true, &settings));
        assert_eq!(timing.hold, 0.0);
        assert!(timing.fade.is_none());
    }
}
