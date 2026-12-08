use std::error::Error;
use std::thread;
use std::time::Duration;

use engine_platform::{Window, WindowConfig};

fn main() -> Result<(), Box<dyn Error>> {
    let config = WindowConfig::new(
        "Gramoria Engine - Platform Smoke Test",
        1280,
        720,
    );

    let mut window = Window::new(config)?;

    println!("Platform smoke test started.");
    println!("Window created successfully.");
    println!("Interact with the window to test input events.");
    println!("Close the window to finish.");

    loop {
        while let Some(event) = window.poll_event()? {
            println!("[EVENT] {event:?}");
        }

        if window.should_close()? {
            println!("Close requested.");
            break;
        }

        thread::sleep(Duration::from_millis(8));
    }

    window.destroy()?;

    println!("Window destroyed successfully.");
    println!("Platform smoke test finished.");

    Ok(())
}