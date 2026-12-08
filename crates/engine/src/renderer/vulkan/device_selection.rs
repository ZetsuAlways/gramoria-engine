//! Deterministic physical-device and queue-family selection policy.

use std::cmp::Reverse;

use ash::vk;

use super::{ApiVersion, PhysicalDeviceInfo, QueueFamilyInfo, VulkanDeviceInventory};

/// Why a physical device cannot be used by the initial renderer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceRejectionReason {
    UnsupportedApiVersion {
        required: ApiVersion,
        available: ApiVersion,
    },
    MissingSwapchainExtension,
    MissingGraphicsQueue,
    MissingPresentQueue,
    MissingSurfaceFormats,
    MissingPresentModes,
}

/// Queue families chosen for graphics submission and surface presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueFamilySelection {
    pub graphics: u32,
    pub present: u32,
}

impl QueueFamilySelection {
    pub fn uses_single_family(self) -> bool {
        self.graphics == self.present
    }
}

/// The selection strategy used to produce a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceSelectionMode {
    /// Rank every eligible adapter using the documented automatic policy.
    Automatic,
    /// Select only this physical-device enumeration index; never fall back.
    ExplicitIndex(usize),
}

/// Evaluation of one physical device in enumeration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceEvaluation {
    pub index: usize,
    pub name: String,
    pub eligible: bool,
    pub selected: bool,
    pub queue_families: Option<QueueFamilySelection>,
    pub rejection_reasons: Vec<DeviceRejectionReason>,
}

/// A selected adapter and the queue families it will use.
///
/// The physical-device handle remains owned by the originating Vulkan
/// instance; this value only borrows the inventory snapshot.
#[derive(Debug)]
pub struct SelectedPhysicalDevice<'inventory, 'instance> {
    pub index: usize,
    pub device: &'inventory PhysicalDeviceInfo<'instance>,
    pub queue_families: QueueFamilySelection,
}

/// Complete, deterministic result of evaluating an inventory.
#[derive(Debug)]
pub struct DeviceSelectionReport<'inventory, 'instance> {
    pub mode: DeviceSelectionMode,
    pub selected: Option<SelectedPhysicalDevice<'inventory, 'instance>>,
    pub evaluations: Vec<DeviceEvaluation>,
}

impl DeviceSelectionReport<'_, '_> {
    /// Returns the selected enumeration index, if a suitable device was found.
    pub fn selected_index(&self) -> Option<usize> {
        self.selected.as_ref().map(|selected| selected.index)
    }

    /// Returns true when every enumerated device was rejected.
    pub fn has_no_eligible_devices(&self) -> bool {
        self.evaluations.iter().all(|evaluation| !evaluation.eligible)
    }
}

impl<'instance> VulkanDeviceInventory<'instance> {
    /// Selects the best eligible device using a deterministic automatic policy.
    ///
    /// Required capabilities are checked before ranking. A combined graphics
    /// and present queue family is preferred. Device type is only a tie-breaker;
    /// vendor ID, device name, and driver version are never used as preferences.
    pub fn select_device(&self) -> DeviceSelectionReport<'_, 'instance> {
        self.select_with_mode(DeviceSelectionMode::Automatic)
    }

    /// Selects only the physical device at the requested inventory index.
    ///
    /// This is intended for diagnostics and adapter debugging. If the index is
    /// absent or that device fails any requirement, no fallback is selected.
    pub fn select_device_by_index(
        &self,
        index: usize,
    ) -> DeviceSelectionReport<'_, 'instance> {
        self.select_with_mode(DeviceSelectionMode::ExplicitIndex(index))
    }

    fn select_with_mode(
        &self,
        mode: DeviceSelectionMode,
    ) -> DeviceSelectionReport<'_, 'instance> {
        let mut evaluations = Vec::with_capacity(self.devices().len());
        for (index, device) in self.devices().iter().enumerate() {
            let evaluation = evaluate_device(index, device);
            evaluations.push(evaluation);
        }

        let selected_index = match mode {
            DeviceSelectionMode::Automatic => evaluations
                .iter()
                .filter(|evaluation| evaluation.eligible)
                .max_by_key(|evaluation| {
                    let device = &self.devices()[evaluation.index];
                    (
                        automatic_score(
                            device.device_type,
                            evaluation
                                .queue_families
                                .expect("eligible devices have queue families"),
                        ),
                        Reverse(evaluation.index),
                    )
                })
                .map(|evaluation| evaluation.index),
            DeviceSelectionMode::ExplicitIndex(index) => evaluations
                .get(index)
                .filter(|evaluation| evaluation.eligible)
                .map(|_| index),
        };

        for evaluation in &mut evaluations {
            evaluation.selected = Some(evaluation.index) == selected_index;
        }

        let selected = selected_index.map(|index| {
            let evaluation = &evaluations[index];
            SelectedPhysicalDevice {
                index,
                device: &self.devices()[index],
                queue_families: evaluation
                    .queue_families
                    .expect("selected devices have queue families"),
            }
        });

        DeviceSelectionReport {
            mode,
            selected,
            evaluations,
        }
    }
}

fn evaluate_device(index: usize, device: &PhysicalDeviceInfo<'_>) -> DeviceEvaluation {
    let candidate = SelectionCandidate {
        api_version: device.api_version,
        supports_swapchain: device.supports_swapchain,
        queue_families: &device.queue_families,
        has_surface_formats: !device.surface_formats.is_empty(),
        has_present_modes: !device.present_modes.is_empty(),
    };
    let (queue_families, rejection_reasons) = evaluate_candidate(&candidate);

    DeviceEvaluation {
        index,
        name: device.name.clone(),
        eligible: rejection_reasons.is_empty(),
        selected: false,
        queue_families,
        rejection_reasons,
    }
}

struct SelectionCandidate<'a> {
    api_version: ApiVersion,
    supports_swapchain: bool,
    queue_families: &'a [QueueFamilyInfo],
    has_surface_formats: bool,
    has_present_modes: bool,
}

fn evaluate_candidate(
    candidate: &SelectionCandidate<'_>,
) -> (Option<QueueFamilySelection>, Vec<DeviceRejectionReason>) {
    let mut rejection_reasons = Vec::new();

    if !candidate.api_version.supports_vulkan_1_1() {
        rejection_reasons.push(DeviceRejectionReason::UnsupportedApiVersion {
            required: ApiVersion {
                major: 1,
                minor: 1,
                patch: 0,
            },
            available: candidate.api_version,
        });
    }

    if !candidate.supports_swapchain {
        rejection_reasons.push(DeviceRejectionReason::MissingSwapchainExtension);
    }

    let graphics_queue = candidate.queue_families.iter().find(|queue| {
        queue.queue_count > 0 && queue.flags.contains(vk::QueueFlags::GRAPHICS)
    });
    let present_queue = candidate
        .queue_families
        .iter()
        .find(|queue| queue.queue_count > 0 && queue.supports_present);

    if graphics_queue.is_none() {
        rejection_reasons.push(DeviceRejectionReason::MissingGraphicsQueue);
    }
    if present_queue.is_none() {
        rejection_reasons.push(DeviceRejectionReason::MissingPresentQueue);
    }

    if !candidate.has_surface_formats {
        rejection_reasons.push(DeviceRejectionReason::MissingSurfaceFormats);
    }
    if !candidate.has_present_modes {
        rejection_reasons.push(DeviceRejectionReason::MissingPresentModes);
    }

    let queue_families = match (graphics_queue, present_queue) {
        (Some(graphics), Some(present)) => {
            // Prefer one family for both roles, even if another family appeared
            // earlier in the enumeration and only supports one of the roles.
            let combined = candidate.queue_families.iter().find(|queue| {
                queue.queue_count > 0
                    && queue.flags.contains(vk::QueueFlags::GRAPHICS)
                    && queue.supports_present
            });
            let chosen_graphics = combined
                .or(graphics)
                .expect("a graphics queue was found above");
            let chosen_present = combined
                .or(present)
                .expect("a present queue was found above");
            Some(QueueFamilySelection {
                graphics: chosen_graphics.index,
                present: chosen_present.index,
            })
        }
        _ => None,
    };

    (queue_families, rejection_reasons)
}

fn automatic_score(device_type: &str, queues: QueueFamilySelection) -> (bool, u8) {
    let device_type_rank = match device_type {
        "Discrete GPU" => 4,
        "Integrated GPU" => 3,
        "Virtual GPU" => 2,
        "CPU" => 1,
        _ => 0,
    };
    (queues.uses_single_family(), device_type_rank)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queue(index: u32, flags: vk::QueueFlags, supports_present: bool) -> QueueFamilyInfo {
        QueueFamilyInfo {
            index,
            queue_count: 1,
            flags,
            timestamp_valid_bits: 0,
            min_image_transfer_granularity: vk::Extent3D::default(),
            supports_present,
        }
    }

    fn candidate<'a>(
        api_version: ApiVersion,
        supports_swapchain: bool,
        queue_families: &'a [QueueFamilyInfo],
        has_surface_formats: bool,
        has_present_modes: bool,
    ) -> SelectionCandidate<'a> {
        SelectionCandidate {
            api_version,
            supports_swapchain,
            queue_families,
            has_surface_formats,
            has_present_modes,
        }
    }

    fn valid_candidate<'a>(queues: &'a [QueueFamilyInfo]) -> SelectionCandidate<'a> {
        candidate(
            ApiVersion {
                major: 1,
                minor: 1,
                patch: 0,
            },
            true,
            queues,
            true,
            true,
        )
    }

    #[test]
    fn accepts_vulkan_1_1_device_with_combined_graphics_present_queue() {
        let queues = [queue(
            0,
            vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE,
            true,
        )];
        let (selection, reasons) = evaluate_candidate(&valid_candidate(&queues));

        assert!(reasons.is_empty());
        assert_eq!(
            selection,
            Some(QueueFamilySelection {
                graphics: 0,
                present: 0,
            })
        );
    }

    #[test]
    fn rejects_vulkan_1_0_device_even_when_other_requirements_are_met() {
        let queues = [queue(0, vk::QueueFlags::GRAPHICS, true)];
        let mut candidate = valid_candidate(&queues);
        candidate.api_version = ApiVersion {
            major: 1,
            minor: 0,
            patch: 50,
        };

        let (_, reasons) = evaluate_candidate(&candidate);

        assert!(reasons.iter().any(|reason| matches!(
            reason,
            DeviceRejectionReason::UnsupportedApiVersion { available, .. }
                if *available == candidate.api_version
        )));
    }

    #[test]
    fn rejects_missing_swapchain_extension() {
        let queues = [queue(0, vk::QueueFlags::GRAPHICS, true)];
        let mut candidate = valid_candidate(&queues);
        candidate.supports_swapchain = false;

        let (_, reasons) = evaluate_candidate(&candidate);

        assert!(reasons.contains(&DeviceRejectionReason::MissingSwapchainExtension));
    }

    #[test]
    fn rejects_missing_graphics_or_present_queue() {
        let present_only = [queue(0, vk::QueueFlags::TRANSFER, true)];
        let (_, reasons) = evaluate_candidate(&valid_candidate(&present_only));
        assert!(reasons.contains(&DeviceRejectionReason::MissingGraphicsQueue));

        let graphics_only = [queue(0, vk::QueueFlags::GRAPHICS, false)];
        let (_, reasons) = evaluate_candidate(&valid_candidate(&graphics_only));
        assert!(reasons.contains(&DeviceRejectionReason::MissingPresentQueue));
    }

    #[test]
    fn rejects_empty_surface_format_or_present_mode_lists() {
        let queues = [queue(0, vk::QueueFlags::GRAPHICS, true)];

        let mut no_formats = valid_candidate(&queues);
        no_formats.has_surface_formats = false;
        let (_, reasons) = evaluate_candidate(&no_formats);
        assert!(reasons.contains(&DeviceRejectionReason::MissingSurfaceFormats));

        let mut no_modes = valid_candidate(&queues);
        no_modes.has_present_modes = false;
        let (_, reasons) = evaluate_candidate(&no_modes);
        assert!(reasons.contains(&DeviceRejectionReason::MissingPresentModes));
    }

    #[test]
    fn accepts_separate_graphics_and_present_families() {
        let queues = [
            queue(0, vk::QueueFlags::GRAPHICS, false),
            queue(1, vk::QueueFlags::TRANSFER, true),
        ];
        let (selection, reasons) = evaluate_candidate(&valid_candidate(&queues));

        assert!(reasons.is_empty());
        assert_eq!(
            selection,
            Some(QueueFamilySelection {
                graphics: 0,
                present: 1,
            })
        );
    }

    #[test]
    fn prefers_combined_family_over_earlier_split_families() {
        let queues = [
            queue(0, vk::QueueFlags::GRAPHICS, false),
            queue(1, vk::QueueFlags::TRANSFER, true),
            queue(2, vk::QueueFlags::GRAPHICS, true),
        ];
        let (selection, reasons) = evaluate_candidate(&valid_candidate(&queues));

        assert!(reasons.is_empty());
        assert_eq!(
            selection,
            Some(QueueFamilySelection {
                graphics: 2,
                present: 2,
            })
        );
    }

    #[test]
    fn combined_queue_preference_outweighs_device_type() {
        let combined_integrated = automatic_score(
            "Integrated GPU",
            QueueFamilySelection {
                graphics: 0,
                present: 0,
            },
        );
        let split_discrete = automatic_score(
            "Discrete GPU",
            QueueFamilySelection {
                graphics: 0,
                present: 1,
            },
        );

        assert!(combined_integrated > split_discrete);
    }

    #[test]
    fn device_type_is_only_a_tie_breaker_for_equal_queue_layouts() {
        let queues = QueueFamilySelection {
            graphics: 0,
            present: 0,
        };

        assert!(automatic_score("Discrete GPU", queues) > automatic_score("Integrated GPU", queues));
        assert_eq!(automatic_score("Other", queues), (true, 0));
    }

    #[test]
    fn zero_queue_families_do_not_satisfy_requirements() {
        let mut no_queues = queue(0, vk::QueueFlags::GRAPHICS, true);
        no_queues.queue_count = 0;
        let (_, reasons) = evaluate_candidate(&valid_candidate(&[no_queues]));

        assert!(reasons.contains(&DeviceRejectionReason::MissingGraphicsQueue));
        assert!(reasons.contains(&DeviceRejectionReason::MissingPresentQueue));
    }
}
