//! Direct Vulkan integration built on top of `ash`.

mod device_inventory;
mod device_selection;
mod instance;
mod loader;
mod surface;

pub use device_selection::{
    DeviceEvaluation,
    DeviceRejectionReason,
    DeviceSelectionMode,
    DeviceSelectionReport,
    QueueFamilySelection,
    SelectedPhysicalDevice,
};
pub use device_inventory::{
    DeviceFeatureSummary,
    PhysicalDeviceInfo,
    QueueFamilyInfo,
    Vulkan11FeatureSummary,
    VulkanDeviceInventory,
};
pub use instance::VulkanInstance;
pub use loader::{ApiVersion, VulkanCapabilities, VulkanError, VulkanLoader};
pub use surface::VulkanSurface;
