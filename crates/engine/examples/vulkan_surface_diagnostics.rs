use std::error::Error;

use engine::renderer::vulkan::{VulkanInstance, VulkanLoader, VulkanSurface};
use engine_platform::{Window, WindowConfig};

fn main() -> Result<(), Box<dyn Error>> {
    let loader = VulkanLoader::load()?;
    let instance = VulkanInstance::create(&loader)?;
    let window = Window::new(WindowConfig::new(
        "Gramoria Engine - Vulkan Surface Diagnostics",
        1280,
        720,
    ))?;

    let surface = VulkanSurface::create(&instance, &window)?;
    println!("Win32 Vulkan surface created successfully");

    drop(surface);
    println!("Vulkan surface destroyed");

    drop(window);
    drop(instance);
    drop(loader);

    println!("Vulkan instance and loader destroyed");
    Ok(())
}
