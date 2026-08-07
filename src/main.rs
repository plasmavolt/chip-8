use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use log::error;
use pixels::{Error, Pixels, SurfaceTexture};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

mod cpu;
mod font;

use cpu::Cpu;
use font::Font;

pub const WIDTH: u32 = 64;
pub const HEIGHT: u32 = 32;
pub const SCALE: u32 = 10;
const FRAME_TIME: Duration = Duration::from_nanos(1_000_000_000 / 60);

struct App {
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
    cpu: Cpu,
}

impl Default for App {
    fn default() -> Self {
        let font = Font::default();
        Self {
            window: None,
            pixels: None,
            cpu: Cpu::new(&font),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_inner_size(LogicalSize::new(WIDTH * SCALE, HEIGHT * SCALE))
                        .with_resizable(false),
                )
                .unwrap(),
        );
        let window_size = window.inner_size();
        let surface_texture =
            SurfaceTexture::new(window_size.width, window_size.height, Arc::clone(&window));
        self.pixels = Some(Pixels::new(WIDTH, HEIGHT, surface_texture).unwrap());
        self.window = Some(Arc::clone(&window));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                if event.physical_key == PhysicalKey::Code(KeyCode::Escape) {
                    event_loop.exit();
                }
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Some(pixels) = self.pixels.as_mut() {
                    self.cpu.draw(pixels.frame_mut());
                    if let Err(e) = pixels.render() {
                        error!("pixels.render: {e}");
                        event_loop.exit();
                    }
                }
            }
            _ => (),
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.cpu.tick().unwrap();
        self.window.as_ref().unwrap().request_redraw();
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + FRAME_TIME));
    }
}

fn main() -> Result<(), Error> {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + FRAME_TIME));
    let mut app = App::default();
    let _ = app.cpu.load_rom(Path::new("./assets/roms/4-flags.ch8"));
    event_loop.run_app(&mut app).unwrap();
    Ok(())
}
