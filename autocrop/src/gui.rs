use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::WindowBuilder;

use crate::crop::CropConfig;

/// Run a GUI window that accepts drag-and-drop of .cbz/.cbr files
pub fn run_gui() -> ! {
    let event_loop = EventLoop::new();

    let _window = WindowBuilder::new()
        .with_title("AutoCrop — Drop .cbz / .cbr files here")
        .with_inner_size(winit::dpi::LogicalSize::new(500.0, 350.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let config = CropConfig::default();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }

            Event::WindowEvent {
                event: WindowEvent::DroppedFile(path),
                ..
            } => {
                println!("\n=== Dropped: {} ===", path.display());
                if path.exists() {
                    if let Err(e) = crate::process_file(&path, &config) {
                        eprintln!("  Error: {e}");
                    }
                } else {
                    eprintln!("  File not found: {}", path.display());
                }
                println!("=== Ready for next drop ===");
            }

            _ => {}
        }
    })
}