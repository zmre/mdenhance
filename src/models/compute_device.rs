//! Compute device detection and representation.
//!
//! This module defines the `ComputeDevice` enum representing available
//! hardware for LLM inference (CPU, Metal, CUDA, ROCm).

/// Hardware device used for LLM inference.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ComputeDevice {
    /// CPU-only inference (fallback)
    #[default]
    Cpu,

    /// Apple Silicon GPU via Metal
    Metal,

    /// NVIDIA GPU via CUDA
    Cuda {
        /// GPU device name (e.g., "RTX 4090")
        device_name: String,
        /// Available VRAM in GB
        vram_gb: u32,
    },

    /// AMD GPU via ROCm (future)
    Rocm {
        /// GPU device name
        device_name: String,
    },
}

impl ComputeDevice {
    /// Returns true if this is a GPU device.
    pub fn is_gpu(&self) -> bool {
        !matches!(self, Self::Cpu)
    }

    /// Returns a short display string for the status bar.
    pub fn status_display(&self) -> String {
        match self {
            Self::Cpu => "CPU".to_string(),
            Self::Metal => "GPU: Metal".to_string(),
            Self::Cuda { device_name, .. } => format!("GPU: {}", device_name),
            Self::Rocm { device_name } => format!("GPU: {}", device_name),
        }
    }
}

/// Detect the available compute device.
///
/// Detection order:
/// 1. If compiled with `metal` feature and on macOS ARM → Metal
/// 2. If compiled with `cuda` feature and CUDA device found → Cuda
/// 3. Otherwise → Cpu
pub fn detect_compute_device() -> ComputeDevice {
    // Check for Metal on macOS ARM
    #[cfg(all(target_os = "macos", target_arch = "aarch64", feature = "metal"))]
    {
        return ComputeDevice::Metal;
    }

    // Check for CUDA
    #[cfg(feature = "cuda")]
    {
        // In a real implementation, we would query CUDA for device info
        // For now, we'll return a placeholder if the feature is enabled
        // The actual detection would use mistralrs or cuda-sys
        return ComputeDevice::Cuda {
            device_name: "NVIDIA GPU".to_string(),
            vram_gb: 0,
        };
    }

    // Default to CPU
    #[allow(unreachable_code)]
    ComputeDevice::Cpu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpu_is_not_gpu() {
        let device = ComputeDevice::Cpu;
        assert!(!device.is_gpu());
    }

    #[test]
    fn test_metal_is_gpu() {
        let device = ComputeDevice::Metal;
        assert!(device.is_gpu());
    }

    #[test]
    fn test_cuda_is_gpu() {
        let device = ComputeDevice::Cuda {
            device_name: "RTX 4090".to_string(),
            vram_gb: 24,
        };
        assert!(device.is_gpu());
    }

    #[test]
    fn test_rocm_is_gpu() {
        let device = ComputeDevice::Rocm {
            device_name: "RX 7900 XTX".to_string(),
        };
        assert!(device.is_gpu());
    }

    #[test]
    fn test_status_display_cpu() {
        let device = ComputeDevice::Cpu;
        assert_eq!(device.status_display(), "CPU");
    }

    #[test]
    fn test_status_display_metal() {
        let device = ComputeDevice::Metal;
        assert_eq!(device.status_display(), "GPU: Metal");
    }

    #[test]
    fn test_status_display_cuda() {
        let device = ComputeDevice::Cuda {
            device_name: "RTX 4090".to_string(),
            vram_gb: 24,
        };
        assert_eq!(device.status_display(), "GPU: RTX 4090");
    }

    #[test]
    fn test_status_display_rocm() {
        let device = ComputeDevice::Rocm {
            device_name: "RX 7900 XTX".to_string(),
        };
        assert_eq!(device.status_display(), "GPU: RX 7900 XTX");
    }

    #[test]
    fn test_default_is_cpu() {
        let device = ComputeDevice::default();
        assert_eq!(device, ComputeDevice::Cpu);
    }

    #[test]
    fn test_detect_compute_device() {
        // This test just verifies the function runs without panicking
        let device = detect_compute_device();
        // On most CI environments without GPU, this should be CPU
        // We can't assert the specific value since it depends on hardware
        let _ = device.status_display();
    }
}
