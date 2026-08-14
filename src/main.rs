use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use log::error;
use pixels::{Error, Pixels, SurfaceTexture};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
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
    key_mapping: HashMap<PhysicalKey, u8>,
}

impl Default for App {
    fn default() -> Self {
        let font = Font::default();
        let key_mapping = HashMap::from([
            (PhysicalKey::Code(KeyCode::Digit1), 0x1),
            (PhysicalKey::Code(KeyCode::Digit2), 0x2),
            (PhysicalKey::Code(KeyCode::Digit3), 0x3),
            (PhysicalKey::Code(KeyCode::Digit4), 0xC),
            (PhysicalKey::Code(KeyCode::KeyQ), 0x4),
            (PhysicalKey::Code(KeyCode::KeyW), 0x5),
            (PhysicalKey::Code(KeyCode::KeyE), 0x6),
            (PhysicalKey::Code(KeyCode::KeyR), 0xD),
            (PhysicalKey::Code(KeyCode::KeyA), 0x7),
            (PhysicalKey::Code(KeyCode::KeyS), 0x8),
            (PhysicalKey::Code(KeyCode::KeyD), 0x9),
            (PhysicalKey::Code(KeyCode::KeyF), 0xE),
            (PhysicalKey::Code(KeyCode::KeyZ), 0xA),
            (PhysicalKey::Code(KeyCode::KeyX), 0x0),
            (PhysicalKey::Code(KeyCode::KeyC), 0xB),
            (PhysicalKey::Code(KeyCode::KeyV), 0xF),
        ]);
        Self {
            window: None,
            pixels: None,
            cpu: Cpu::new(&font),
            key_mapping,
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
                } else if let Some(key) = self.key_mapping.get(&event.physical_key).copied() {
                    match event.state {
                        ElementState::Pressed => self.cpu.key_pressed(key),
                        ElementState::Released => self.cpu.key_released(),
                    }
                    // problems:
                    // - if key is released before next clock cycle update, key is not
                    //   registered at all
                    // - multiple key input not possible. i'm guessing this is just a limitation
                    //   with chip-8 generally though
                    //   - WRONG! it's because i'm stupid
                    //
                    // todo: handle non-input keys w/ message?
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
    let _ = app.cpu.load_rom(Path::new(
        "./assets/roms/games/Space Invaders [David Winter].ch8",
    ));
    event_loop.run_app(&mut app).unwrap();
    Ok(())
}
