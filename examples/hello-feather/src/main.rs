use std::cell::RefCell;
use std::rc::Rc;

use feather_core::{AppConfig, FeatherApp};
use feather_renderer::{
    ContentSource, InputCommand, RenderSurface, RendererBackend, RendererConfig,
};
use feather_window::{NativeWindow, WindowConfig, WindowEvent, run_event_loop};

#[cfg(not(feature = "servo"))]
use feather_renderer::NativeSurfaceBackend as ActiveBackend;
#[cfg(feature = "servo")]
use feather_renderer::ServoBackend as ActiveBackend;

const TEST_HTML: &str = include_str!("../assets/index.html");

fn main() {
    if let Err(err) = run() {
        eprintln!("Feather fatal error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = FeatherApp::new(AppConfig::new("Hello Feather"))?;
    app.mark_ready()?;
    app.mark_running()?;

    let app_state = Rc::new(RefCell::new(app));
    let surface_slot: Rc<RefCell<Option<Box<dyn RenderSurface>>>> = Rc::new(RefCell::new(None));

    let app_for_events = Rc::clone(&app_state);
    let surface_for_events = Rc::clone(&surface_slot);

    let window = NativeWindow::create(
        WindowConfig::new("Hello Feather — Native Windows Runtime", 960, 620),
        move |event| match event {
            WindowEvent::Resized { width, height, .. } => {
                if let Some(surface) = surface_for_events.borrow_mut().as_mut() {
                    let _ = surface.resize(width, height);
                    let _ = surface.render();
                }
            }
            WindowEvent::MouseMove { x, y, .. } => {
                if let Some(surface) = surface_for_events.borrow_mut().as_mut() {
                    surface.handle_input(InputCommand::MouseMove { x, y });
                }
            }
            WindowEvent::MouseButton {
                button,
                pressed,
                x,
                y,
                ..
            } => {
                if let Some(surface) = surface_for_events.borrow_mut().as_mut() {
                    surface.handle_input(InputCommand::MouseButton {
                        button,
                        pressed,
                        x,
                        y,
                    });
                }
            }
            WindowEvent::MouseWheel {
                delta_x,
                delta_y,
                x,
                y,
                ..
            } => {
                if let Some(surface) = surface_for_events.borrow_mut().as_mut() {
                    surface.handle_input(InputCommand::Wheel {
                        delta_x,
                        delta_y,
                        x,
                        y,
                    });
                }
            }
            WindowEvent::UserWake { .. } | WindowEvent::Paint { .. } => {
                if let Some(surface) = surface_for_events.borrow_mut().as_mut() {
                    let _ = surface.render();
                }
            }
            WindowEvent::CloseRequested { .. } => {
                let _ = app_for_events.borrow_mut().request_quit();
            }
            _ => {}
        },
    )?;

    let mut backend = ActiveBackend::new();
    assert!(backend.is_chromium_free());

    let mut surface = backend.create_surface(&window.handle(), RendererConfig::default())?;
    let (w, h) = window.client_size();
    surface.resize(w, h)?;
    surface.load(ContentSource::Html(TEST_HTML.to_string()))?;

    *surface_slot.borrow_mut() = Some(surface);
    window.request_redraw();

    run_event_loop()?;
    app_state.borrow_mut().mark_terminated()?;

    Ok(())
}
