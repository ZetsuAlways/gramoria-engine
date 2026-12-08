use std::error::Error;

use engine::renderer::vulkan::VulkanLoader;

fn main() -> Result<(), Box<dyn Error>> {
    let loader = VulkanLoader::load()?;
    let capabilities = loader.capabilities();

    println!("Vulkan loader API version: {}", capabilities.api_version());
    println!(
        "Vulkan 1.1 baseline: {}",
        if capabilities.api_version().supports_vulkan_1_1() {
            "available"
        } else {
            "not available"
        }
    );
    println!(
        "Win32 surface extension pair: {}",
        if capabilities.has_win32_surface_extensions() {
            "available"
        } else {
            "missing"
        }
    );
    println!(
        "VK_EXT_debug_utils: {}",
        if capabilities.has_debug_utils() {
            "available"
        } else {
            "missing"
        }
    );
    println!(
        "VK_LAYER_KHRONOS_validation: {}",
        if capabilities.has_khronos_validation_layer() {
            "available"
        } else {
            "missing"
        }
    );

    println!();
    println!(
        "Instance extensions ({}):",
        capabilities.instance_extensions().len()
    );
    for extension in capabilities.instance_extensions() {
        println!("  {extension}");
    }

    println!();
    println!(
        "Instance layers ({}):",
        capabilities.instance_layers().len()
    );
    for layer in capabilities.instance_layers() {
        println!("  {layer}");
    }

    Ok(())
}
