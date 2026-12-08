use std::error::Error;

use engine::renderer::vulkan::{
    PhysicalDeviceInfo, VulkanDeviceInventory, VulkanInstance, VulkanLoader, VulkanSurface,
};
use engine_platform::{Window, WindowConfig};

fn main() -> Result<(), Box<dyn Error>> {
    let loader = VulkanLoader::load()?;
    let instance = VulkanInstance::create(&loader)?;
    let window = Window::new(WindowConfig::new(
        "Gramoria Engine - Physical Device Inventory",
        1280,
        720,
    ))?;
    let surface = VulkanSurface::create(&instance, &window)?;

    println!("Vulkan physical-device inventory");
    println!("================================");

    let inventory = VulkanDeviceInventory::query(&surface)?;
    if inventory.is_empty() {
        println!("No Vulkan physical devices were enumerated.");
    }

    for (index, device) in inventory.devices().iter().enumerate() {
        print_device(index, device);
    }

    let selection = match std::env::args().nth(1) {
        Some(index) => {
            let index = index.parse::<usize>()?;
            inventory.select_device_by_index(index)
        }
        None => inventory.select_device(),
    };

    println!();
    println!("Device selection report");
    println!("=======================");
    println!("Selection mode: {:?}", selection.mode);
    for evaluation in &selection.evaluations {
        println!(
            "  Device #{}: eligible={}, selected={}, queues={:?}, rejections={:?}",
            evaluation.index,
            evaluation.eligible,
            evaluation.selected,
            evaluation.queue_families,
            evaluation.rejection_reasons,
        );
    }

    match &selection.selected {
        Some(selected) => println!(
            "Selected device #{}: {} (graphics queue {}, present queue {})",
            selected.index,
            selected.device.name,
            selected.queue_families.graphics,
            selected.queue_families.present,
        ),
        None => println!("No device selected."),
    }

    drop(selection);
    drop(inventory);
    drop(surface);
    drop(window);
    drop(instance);
    drop(loader);

    println!("Vulkan inventory resources destroyed");
    Ok(())
}

fn print_device(index: usize, device: &PhysicalDeviceInfo<'_>) {
    println!();
    println!("Device #{index}: {}", device.name);
    println!("  Type: {}", device.device_type);
    println!("  Vendor ID: 0x{:04X}", device.vendor_id);
    println!("  Device ID: 0x{:04X}", device.device_id);
    println!("  API version: {}", device.api_version);
    println!(
        "  Driver version (raw/vendor-specific): 0x{:08X}",
        device.driver_version_raw
    );
    println!("  VK_KHR_swapchain: {}", device.supports_swapchain);
    println!("  Graphics queue: {}", device.has_graphics_queue());
    println!("  Present queue: {}", device.has_present_queue());
    println!(
        "  Shared graphics + present queue: {}",
        device.has_graphics_and_present_queue()
    );
    println!("  Surface formats available: {}", device.surface_formats.len());
    println!("  Present modes available: {}", device.present_modes.len());
    println!("  Usable surface lists: {}", device.has_usable_surface_support());

    println!("  Selected core features: {:#?}", device.features);
    println!(
        "  Complete Vulkan 1.0 core feature set: {:#?}",
        device.core_features
    );
    println!(
        "  Vulkan 1.1 core features: {:#?}",
        device.vulkan_11_features
    );

    println!("  Queue families:");
    if device.queue_families.is_empty() {
        println!("    (none)");
    }
    for queue in &device.queue_families {
        println!(
            "    #{:02}: count={}, flags={:?}, present={}, timestamp_bits={}, transfer_granularity={}x{}x{}",
            queue.index,
            queue.queue_count,
            queue.flags,
            queue.supports_present,
            queue.timestamp_valid_bits,
            queue.min_image_transfer_granularity.width,
            queue.min_image_transfer_granularity.height,
            queue.min_image_transfer_granularity.depth,
        );
    }

    let caps = &device.surface_capabilities;
    println!("  Surface capabilities:");
    println!(
        "    Image count: min={}, max={} (0 means no maximum)",
        caps.min_image_count, caps.max_image_count
    );
    println!(
        "    Current extent: {}x{}",
        caps.current_extent.width, caps.current_extent.height
    );
    println!(
        "    Min extent: {}x{}",
        caps.min_image_extent.width, caps.min_image_extent.height
    );
    println!(
        "    Max extent: {}x{}",
        caps.max_image_extent.width, caps.max_image_extent.height
    );
    println!("    Max image array layers: {}", caps.max_image_array_layers);
    println!("    Supported usage: {:?}", caps.supported_usage_flags);
    println!("    Supported transforms: {:?}", caps.supported_transforms);
    println!("    Current transform: {:?}", caps.current_transform);
    println!(
        "    Supported composite alpha: {:?}",
        caps.supported_composite_alpha
    );

    println!("  Surface formats:");
    for format in &device.surface_formats {
        println!("    {:?} / {:?}", format.format, format.color_space);
    }

    println!("  Present modes:");
    for mode in &device.present_modes {
        println!("    {mode:?}");
    }

    println!("  Device extensions ({}):", device.extensions.len());
    for extension in &device.extensions {
        println!("    {extension}");
    }
}
