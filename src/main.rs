#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(any(target_os = "windows", target_os = "linux"))]
mod desktop_options;

#[cfg(any(target_os = "windows", target_os = "linux"))]
use anyhow::ensure;
use anyhow::{Context, Result};
use deep_sky_glide::{
    Player,
    settings::{Settings, app_env},
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Fullscreen, Window, WindowAttributes, WindowId},
};

#[derive(Clone, Copy)]
enum Mode {
    Preview,
    Saver,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Embedded(usize),
}

impl Mode {
    fn saver(self) -> bool {
        matches!(self, Self::Saver)
    }
}

struct Display {
    window: Arc<Window>,
    player: Player,
    first_pointer: Option<PhysicalPosition<f64>>,
}

impl Display {
    fn resize(&mut self) {
        let size = self.window.inner_size();
        let points = size.to_logical::<f64>(self.window.scale_factor());
        self.player
            .resize([size.width, size.height], [points.width, points.height]);
    }
}

struct Saver {
    mode: Mode,
    assets: PathBuf,
    settings: Settings,
    windows: HashMap<WindowId, Display>,
    last_draw: Instant,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    last_parent_check: Instant,
    started_at: Instant,
    stop_at: Option<Instant>,
    error: Option<anyhow::Error>,
    diagnostics: bool,
}

impl Saver {
    fn create(&mut self, event_loop: &ActiveEventLoop, attrs: WindowAttributes) -> Result<()> {
        let window = Arc::new(event_loop.create_window(attrs)?);
        if self.mode.saver() {
            window.set_cursor_visible(false);
        }
        let size = window.inner_size();
        let points = size.to_logical::<f64>(window.scale_factor());
        let player = Player::window(
            window.clone(),
            [size.width, size.height],
            [points.width, points.height],
            &self.assets,
            self.settings.clone(),
        )?;
        self.windows.insert(
            window.id(),
            Display {
                window,
                player,
                first_pointer: None,
            },
        );
        Ok(())
    }

    fn stop(&mut self, event_loop: &ActiveEventLoop, error: anyhow::Error) {
        self.error = Some(error);
        event_loop.exit();
    }

    fn create_windows(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let attrs = Window::default_attributes().with_title("Deep Sky Glide");
        match self.mode {
            Mode::Preview => self.create(
                event_loop,
                attrs.with_inner_size(PhysicalSize::new(1200, 750)),
            ),
            Mode::Saver => {
                let monitors: Vec<_> = event_loop.available_monitors().collect();
                if monitors.is_empty() {
                    return self.create(
                        event_loop,
                        attrs.with_fullscreen(Some(Fullscreen::Borderless(None))),
                    );
                }
                for monitor in monitors {
                    self.create(
                        event_loop,
                        attrs
                            .clone()
                            .with_fullscreen(Some(Fullscreen::Borderless(Some(monitor)))),
                    )?;
                }
                Ok(())
            }
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            Mode::Embedded(parent) => self.create(event_loop, parent_window(attrs, parent)?),
        }
    }
}

impl ApplicationHandler for Saver {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.windows.is_empty() {
            match self.create_windows(event_loop) {
                Ok(()) => self.started_at = Instant::now(),
                Err(error) => self.stop(event_loop, error),
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(display) = self.windows.get_mut(&id) else {
            return;
        };
        // Windows can send an Alt press while winit activates a fullscreen window.
        let accepts_input = self.started_at.elapsed() >= Duration::from_millis(400);
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => {
                if self.diagnostics {
                    eprintln!("Window closed: {event:?}");
                }
                event_loop.exit();
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => display.resize(),
            WindowEvent::CursorMoved { position, .. } if self.mode.saver() => {
                let start = display.first_pointer.get_or_insert(position);
                if !accepts_input {
                    *start = position;
                } else if (position.x - start.x).hypot(position.y - start.y) >= 8.0 {
                    if self.diagnostics {
                        eprintln!("Fullscreen saver exited on pointer movement");
                    }
                    event_loop.exit();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            }
            | WindowEvent::MouseWheel { .. }
                if self.mode.saver() && accepts_input =>
            {
                if self.diagnostics {
                    eprintln!("Fullscreen saver exited on mouse input");
                }
                event_loop.exit()
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if event.logical_key == Key::Named(NamedKey::Escape)
                    || (self.mode.saver() && accepts_input)
                {
                    if self.diagnostics {
                        eprintln!("Saver exited on keyboard input: {:?}", event.logical_key);
                    }
                    event_loop.exit();
                } else if matches!(self.mode, Mode::Preview) {
                    match event.logical_key.as_ref() {
                        Key::Named(NamedKey::Space) => display.player.toggle_pause(),
                        Key::Character("n" | "N") => display.player.next_photo(),
                        Key::Character("s" | "S") => {
                            if let Err(error) = std::env::current_exe().and_then(|exe| {
                                std::process::Command::new(exe).arg("--settings").spawn()
                            }) {
                                eprintln!("{error:#}");
                            }
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let size = display.window.inner_size();
                if size.width > 0
                    && size.height > 0
                    && let Err(error) = display.player.frame()
                {
                    self.stop(event_loop, error);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if self.stop_at.is_some_and(|time| now >= time) {
            event_loop.exit();
            return;
        }
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        if let Mode::Embedded(parent) = self.mode
            && now.duration_since(self.last_parent_check) >= Duration::from_millis(400)
        {
            self.last_parent_check = now;
            match parent_size(parent) {
                Ok(size) => {
                    for display in self.windows.values() {
                        if display.window.inner_size() != size {
                            let _ = display.window.request_inner_size(size);
                        }
                    }
                }
                Err(_) => {
                    event_loop.exit();
                    return;
                }
            }
        }
        let interval = Duration::from_secs_f64(1.0 / f64::from(self.settings.frames_per_second))
            .max(Duration::from_nanos(1));
        if now.duration_since(self.last_draw) >= interval {
            self.last_draw = now;
            for display in self.windows.values() {
                display.window.request_redraw();
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.last_draw + interval));
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Drop graphics surfaces while the event loop still owns the display connection.
        self.windows.clear();
    }
}

#[cfg(target_os = "windows")]
fn parent_size(parent: usize) -> Result<PhysicalSize<u32>> {
    use windows_sys::Win32::{Foundation::RECT, UI::WindowsAndMessaging::GetClientRect};
    let mut rect = RECT::default();
    // GetClientRect validates the handle and writes to a live stack buffer.
    ensure!(
        unsafe { GetClientRect(parent as _, &mut rect) } != 0,
        "Preview window is unavailable"
    );
    Ok(PhysicalSize::new(
        (rect.right - rect.left).max(1) as u32,
        (rect.bottom - rect.top).max(1) as u32,
    ))
}

#[cfg(target_os = "windows")]
fn parent_window(attrs: WindowAttributes, parent: usize) -> Result<WindowAttributes> {
    use wgpu::rwh::{RawWindowHandle, Win32WindowHandle};
    let size = parent_size(parent)?;
    let handle = std::num::NonZeroIsize::new(parent as isize).context("Missing preview window")?;
    // Windows supplied this live parent handle in its /p invocation.
    Ok(unsafe {
        attrs.with_parent_window(Some(RawWindowHandle::Win32(Win32WindowHandle::new(handle))))
    }
    .with_position(PhysicalPosition::new(0, 0))
    .with_inner_size(size)
    .with_decorations(false))
}

#[cfg(target_os = "linux")]
fn parent_size(parent: usize) -> Result<PhysicalSize<u32>> {
    use x11rb::protocol::xproto::ConnectionExt;
    let (connection, _) = x11rb::connect(None)?;
    let geometry = connection.get_geometry(parent.try_into()?)?.reply()?;
    Ok(PhysicalSize::new(
        u32::from(geometry.width).max(1),
        u32::from(geometry.height).max(1),
    ))
}

#[cfg(target_os = "linux")]
fn parent_window(attrs: WindowAttributes, parent: usize) -> Result<WindowAttributes> {
    use winit::platform::x11::WindowAttributesExtX11;
    Ok(attrs
        .with_embed_parent_window(parent.try_into()?)
        .with_decorations(false)
        .with_position(PhysicalPosition::new(0, 0))
        .with_inner_size(parent_size(parent)?))
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn parse_handle(input: &str) -> Result<usize> {
    let value = if let Some(hex) = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
    {
        usize::from_str_radix(hex, 16)?
    } else {
        input.parse()?
    };
    ensure!(value != 0, "Window handle cannot be zero");
    Ok(value)
}

fn assets_dir() -> Result<PathBuf> {
    if let Some(path) = app_env("ASSETS") {
        return Ok(path.into());
    }
    let executable = std::env::current_exe()?;
    let directory = executable.parent().context("No executable directory")?;
    let adjacent = directory.join("Assets");
    if adjacent.is_dir() {
        return Ok(adjacent);
    }
    Ok(directory.join("../Resources/Assets"))
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut mode = Mode::Preview;
    if let Some(command) = args.first() {
        let (switch, inline) = command.split_once(':').unwrap_or((command, ""));
        match switch.to_ascii_lowercase().as_str() {
            #[cfg(target_os = "macos")]
            "--settings" | "/c" | "-c" => return Settings::edit(),
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            "--settings" | "/c" | "-c" => return desktop_options::open(assets_dir()?),
            "--saver" | "/s" | "-s" => mode = Mode::Saver,
            "--preview" => {}
            #[cfg(target_os = "windows")]
            "/p" | "-p" => {
                let value = if inline.is_empty() {
                    args.get(1).context("Missing preview parent window")?
                } else {
                    inline
                };
                mode = Mode::Embedded(parse_handle(value)?);
            }
            _ => anyhow::bail!("Use --preview, --saver or --settings"),
        }
        #[cfg(not(target_os = "windows"))]
        let _ = inline;
    }
    #[cfg(target_os = "linux")]
    if let Some(parent) = std::env::var_os("XSCREENSAVER_WINDOW") {
        mode = Mode::Embedded(parse_handle(
            parent.to_str().context("Invalid X11 window handle")?,
        )?);
    }
    let event_loop = {
        let mut builder = EventLoop::builder();
        #[cfg(target_os = "linux")]
        if matches!(mode, Mode::Embedded(_)) {
            use winit::platform::x11::EventLoopBuilderExtX11;
            builder.with_x11();
        }
        builder.build()?
    };
    let now = Instant::now();
    let stop_at = app_env("EXIT_AFTER")
        .and_then(|text| text.to_str()?.parse::<u64>().ok())
        .map(|seconds| now + Duration::from_secs(seconds.min(3600)));
    let mut saver = Saver {
        mode,
        assets: assets_dir()?,
        settings: Settings::load()?,
        windows: HashMap::new(),
        last_draw: now,
        started_at: now,
        stop_at,
        error: None,
        diagnostics: app_env("DIAGNOSTICS").is_some(),
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        last_parent_check: now,
    };
    event_loop.run_app(&mut saver)?;
    if let Some(error) = saver.error {
        return Err(error);
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Deep Sky Glide: {error:#}");
            std::process::ExitCode::FAILURE
        }
    }
}
