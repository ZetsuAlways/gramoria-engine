use std::error::Error;

use engine::renderer::vulkan::{VulkanInstance, VulkanLoader};

fn main() -> Result<(), Box<dyn Error>> {
    let loader = VulkanLoader::load()?;
    let instance = VulkanInstance::create(&loader)?;

    println!("Vulkan instance created successfully");
    println!("Requested Vulkan API version: {}", instance.api_version());
    println!(
        "VK_LAYER_KHRONOS_validation: {}",
        if instance.validation_enabled() {
            "enabled"
        } else {
            "unavailable"
        }
    );
    println!(
        "VK_EXT_debug_utils: {}",
        if instance.debug_utils_enabled() {
            "enabled"
        } else {
            "unavailable"
        }
    );

    drop(instance);
    println!("Vulkan instance and debug messenger destroyed");

    Ok(())
}
