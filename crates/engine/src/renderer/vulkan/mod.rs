//! Direct Vulkan integration built on top of `ash`.

mod loader;

pub use loader::{ApiVersion, VulkanCapabilities, VulkanError, VulkanLoader};
