// Windows에서 콘솔 창을 띄우지 않음
#![cfg_attr(windows, windows_subsystem = "windows")]

mod clock;
mod platform;
mod render;

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId, WindowLevel};

const FRAME: Duration = Duration::from_millis(100); // 10fps (별 반짝임/햇살 회전)
const RADIUS: f64 = 10.0;

struct App {
    renderer: render::Renderer,
    start: Instant,
    window: Option<Rc<Window>>,
    surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    pending_pos: Option<(PhysicalPosition<i32>, Instant)>,
}

fn config_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("world-clock-widget").join("position.txt"))
}

fn load_pos() -> Option<PhysicalPosition<i32>> {
    let s = std::fs::read_to_string(config_path()?).ok()?;
    let mut it = s.split_whitespace().map(|v| v.parse::<i32>());
    Some(PhysicalPosition::new(it.next()?.ok()?, it.next()?.ok()?))
}

fn save_pos(p: PhysicalPosition<i32>) {
    if let Some(path) = config_path() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, format!("{} {}", p.x, p.y));
    }
}

/// 저장된 위치가 현재 연결된 모니터 안에 있는지 확인, 아니면 주 모니터 오른쪽 위
fn initial_pos(el: &ActiveEventLoop) -> Option<PhysicalPosition<i32>> {
    if let Some(p) = load_pos() {
        let visible = el.available_monitors().any(|m| {
            let (mp, ms) = (m.position(), m.size());
            p.x >= mp.x && p.y >= mp.y && p.x < mp.x + ms.width as i32 - 20 && p.y < mp.y + ms.height as i32 - 20
        });
        if visible {
            return Some(p);
        }
    }
    let m = el.primary_monitor().or_else(|| el.available_monitors().next())?;
    let sf = m.scale_factor();
    let w = (render::W * sf) as i32;
    let margin = (40.0 * sf) as i32;
    Some(PhysicalPosition::new(m.position().x + m.size().width as i32 - w - margin, m.position().y + margin))
}

impl App {
    fn redraw(&mut self) {
        let (Some(window), Some(surface)) = (self.window.as_ref(), self.surface.as_mut()) else { return };
        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
        if surface.resize(w, h).is_err() {
            return;
        }
        let t = self.start.elapsed().as_secs_f64();
        let Some(pm) = self.renderer.render(chrono::Utc::now(), t, w.get(), h.get()) else { return };
        let Ok(mut buf) = surface.buffer_mut() else { return };
        for (dst, px) in buf.iter_mut().zip(pm.pixels()) {
            let c = px.demultiply();
            *dst = ((c.red() as u32) << 16) | ((c.green() as u32) << 8) | c.blue() as u32;
        }
        let _ = buf.present();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let mut attrs = Window::default_attributes()
            .with_title("World Clock")
            .with_inner_size(LogicalSize::new(render::W, render::H))
            .with_resizable(false)
            .with_decorations(false)
            .with_window_level(WindowLevel::AlwaysOnBottom)
            .with_visible(false);
        if let Some(p) = initial_pos(el) {
            attrs = attrs.with_position(p);
        }
        #[cfg(windows)]
        {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs = attrs.with_skip_taskbar(true);
        }
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs = attrs.with_has_shadow(false);
            attrs = attrs.with_transparent(true);
        }

        let window = Rc::new(el.create_window(attrs).expect("창 생성 실패"));
        let ctx = softbuffer::Context::new(window.clone()).expect("softbuffer context");
        let surface = softbuffer::Surface::new(&ctx, window.clone()).expect("softbuffer surface");
        self.surface = Some(surface);
        platform::setup(&window, RADIUS);
        self.window = Some(window.clone());
        self.redraw();
        window.set_visible(true);
        platform::send_to_bottom(&window);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(w) = &self.window {
                    platform::setup(w, RADIUS);
                    w.request_redraw();
                }
            }
            WindowEvent::Moved(p) => self.pending_pos = Some((p, Instant::now())),
            WindowEvent::Focused(true) => {
                // 클릭해도 다른 창 위로 올라오지 않게
                if let Some(w) = &self.window {
                    platform::send_to_bottom(w);
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                if let Some(w) = &self.window {
                    let _ = w.drag_window();
                    platform::send_to_bottom(w);
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Right, .. } => {
                let answer = rfd::MessageDialog::new()
                    .set_title("세계 시계")
                    .set_description("위젯을 종료할까요?")
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show();
                if answer == rfd::MessageDialogResult::Yes {
                    if let Some((p, _)) = self.pending_pos.take() {
                        save_pos(p);
                    }
                    el.exit();
                } else if let Some(w) = &self.window {
                    platform::send_to_bottom(w);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some((p, at)) = self.pending_pos {
            if at.elapsed() > Duration::from_millis(500) {
                save_pos(p);
                self.pending_pos = None;
            }
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + FRAME));
    }
}

/// `--png <파일> [UTC 시각 RFC3339]` : 창 없이 미리보기 PNG를 저장
fn render_png(args: &[String]) -> bool {
    let Some(i) = args.iter().position(|a| a == "--png") else { return false };
    let out = args.get(i + 1).cloned().unwrap_or_else(|| "preview.png".into());
    let now = args
        .get(i + 2)
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.with_timezone(&chrono::Utc))
        .unwrap_or_else(chrono::Utc::now);
    let scale = 4.0;
    let r = render::Renderer::new();
    let pm = r
        .render(now, 0.8, (render::W * scale) as u32, (render::H * scale) as u32)
        .expect("렌더 실패");
    pm.save_png(&out).expect("PNG 저장 실패");
    true
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if render_png(&args) {
        return;
    }

    let mut builder = EventLoop::builder();
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        builder.with_activation_policy(ActivationPolicy::Accessory); // Dock 아이콘 숨김
    }
    let event_loop = builder.build().expect("event loop");
    let mut app = App {
        renderer: render::Renderer::new(),
        start: Instant::now(),
        window: None,
        surface: None,
        pending_pos: None,
    };
    let _ = event_loop.run_app(&mut app);
}
