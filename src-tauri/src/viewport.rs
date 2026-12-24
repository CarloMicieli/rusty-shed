//! Viewport management module for cross-platform resolution-aware window sizing.
//!
//! This module provides functionality to calculate and set appropriate window dimensions
//! based on the physical screen width. It supports Desktop and Android platforms with
//! proper guards for mobile-incompatible APIs.

use tauri::{Runtime, WebviewWindow};

#[cfg(not(mobile))]
use tauri::LogicalSize;

/// Calculates the minimum logical window dimensions based on physical screen width.
///
/// This pure function determines appropriate window dimensions based on three thresholds:
/// - **4K displays** (> 3000px physical): 1600×1000 (accounts for 2x DPI scaling)
/// - **QHD displays** (> 2000px physical): 1280×800
/// - **HD/Default displays** (≤ 2000px): 1024×768
///
/// # Arguments
///
/// * `physical_width` - The physical width of the screen in pixels
///
/// # Returns
///
/// A tuple of `(width, height)` representing logical dimensions in pixels
pub fn calculate_min_size(physical_width: u32) -> (f64, f64) {
    match physical_width {
        w if w > 3000 => (1600.0, 1000.0), // 4K - larger to account for high DPI
        w if w > 2000 => (1280.0, 800.0),  // QHD
        _ => (1024.0, 768.0),              // HD
    }
}

/// Smallest logical window size in development builds: a small phone, so the mobile
/// layout can be tested by narrowing the desktop window.
#[cfg(not(mobile))]
const DEV_MIN_SIZE: (f64, f64) = (360.0, 640.0);

/// Returns how small the user may make the window.
///
/// Release builds never go below the initial size; development builds go down to
/// [`DEV_MIN_SIZE`].
#[cfg(not(mobile))]
fn smallest_allowed_size(initial_size: (f64, f64), is_dev_build: bool) -> (f64, f64) {
    if is_dev_build {
        DEV_MIN_SIZE
    } else {
        initial_size
    }
}

/// Initial logical window size when no monitor can be detected.
#[cfg(not(mobile))]
const FALLBACK_SIZE: (f64, f64) = (1024.0, 768.0);

/// Window operations needed to set up the viewport, abstracted for testing.
#[cfg(not(mobile))]
trait ViewportWindow {
    /// Physical width of the monitor to size the window for, or `None` if none is known.
    fn monitor_width(&self) -> Result<Option<u32>, Box<dyn std::error::Error>>;
    fn set_min_size(&self, width: f64, height: f64) -> Result<(), Box<dyn std::error::Error>>;
    fn set_size(&self, width: f64, height: f64) -> Result<(), Box<dyn std::error::Error>>;
}

#[cfg(not(mobile))]
impl<R: Runtime> ViewportWindow for WebviewWindow<R> {
    fn monitor_width(&self) -> Result<Option<u32>, Box<dyn std::error::Error>> {
        // On Wayland a window may have no current monitor until it is on screen, and the
        // compositor may not report a primary one.
        if let Some(monitor) = self.current_monitor()? {
            return Ok(Some(monitor.size().width));
        }
        if let Some(monitor) = self.primary_monitor()? {
            return Ok(Some(monitor.size().width));
        }

        // The window could open on any monitor, so size it for the narrowest.
        Ok(self
            .available_monitors()?
            .iter()
            .map(|monitor| monitor.size().width)
            .min())
    }

    fn set_min_size(&self, width: f64, height: f64) -> Result<(), Box<dyn std::error::Error>> {
        self.set_min_size(Some(LogicalSize::new(width, height)))?;
        Ok(())
    }

    fn set_size(&self, width: f64, height: f64) -> Result<(), Box<dyn std::error::Error>> {
        self.set_size(LogicalSize::new(width, height))?;
        Ok(())
    }
}

#[cfg(not(mobile))]
fn setup_viewport_for_window(
    window: &impl ViewportWindow,
    is_dev_build: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let (width, height) = match window.monitor_width()? {
        Some(physical_width) => {
            tracing::info!("Detected monitor with physical width: {}px", physical_width);
            calculate_min_size(physical_width)
        }
        None => {
            tracing::info!("No monitor detected, using the fallback window size");
            FALLBACK_SIZE
        }
    };

    tracing::info!(
        "Setting window dimensions to {}×{} (logical)",
        width,
        height
    );

    let (min_width, min_height) = smallest_allowed_size((width, height), is_dev_build);
    window.set_min_size(min_width, min_height)?;
    window.set_size(width, height)?;

    Ok(())
}

/// Sets the minimum and initial window sizes based on the monitor's dimensions.
///
/// Uses the window's current monitor, then the primary monitor, then the narrowest
/// available one. If no monitor is detected, a default size is applied.
///
/// # Arguments
///
/// * `window` - A reference to the Tauri `WebviewWindow`
///
/// # Errors
///
/// Returns an error if querying the monitors or resizing the window fails.
#[cfg(not(mobile))]
pub fn setup_viewport<R: Runtime>(
    window: &WebviewWindow<R>,
) -> Result<(), Box<dyn std::error::Error>> {
    setup_viewport_for_window(window, cfg!(debug_assertions))?;

    Ok(())
}

/// Mobile-compatible stub for viewport setup.
///
/// On mobile platforms, this function is available but performs no operations,
/// as window resizing APIs are not supported on Android.
///
/// # Arguments
///
/// * `window` - A reference to the Tauri `WebviewWindow`
///
/// # Returns
///
/// Always returns `Ok(())` on mobile platforms
#[cfg(mobile)]
pub fn setup_viewport<R: Runtime>(
    _window: &WebviewWindow<R>,
) -> Result<(), Box<dyn std::error::Error>> {
    tracing::info!("Viewport setup skipped on mobile platform");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[cfg(not(mobile))]
    use std::cell::RefCell;

    #[test]
    fn it_should_calculate_the_min_size_on_4k() {
        // Test 4K threshold (> 3000px)
        let (width, height) = calculate_min_size(3840);
        assert_eq!(width, 1600.0);
        assert_eq!(height, 1000.0);

        // Edge case: just above 3000
        let (width, height) = calculate_min_size(3001);
        assert_eq!(width, 1600.0);
        assert_eq!(height, 1000.0);
    }

    #[test]
    fn it_should_calculate_the_min_size_on_qhd() {
        // Test QHD threshold (> 2000px, <= 3000px)
        let (width, height) = calculate_min_size(2560);
        assert_eq!(width, 1280.0);
        assert_eq!(height, 800.0);
        // Edge case: just above 2000
        let (width, height) = calculate_min_size(2001);
        assert_eq!(width, 1280.0);
        assert_eq!(height, 800.0);

        // Edge case: at 3000
        let (width, height) = calculate_min_size(3000);
        assert_eq!(width, 1280.0);
        assert_eq!(height, 800.0);
    }

    #[test]
    fn it_should_calculate_the_min_size_on_hd() {
        // Test HD/Default threshold (<= 2000px)
        let (width, height) = calculate_min_size(1920);
        assert_eq!(width, 1024.0);
        assert_eq!(height, 768.0);

        // Edge case: at 2000
        let (width, height) = calculate_min_size(2000);
        assert_eq!(width, 1024.0);
        assert_eq!(height, 768.0);

        // Very small display
        let (width, height) = calculate_min_size(1024);
        assert_eq!(width, 1024.0);
        assert_eq!(height, 768.0);
    }

    #[cfg(not(mobile))]
    #[derive(Default)]
    struct FakeWindow {
        monitor_width: Option<u32>,
        min_size: RefCell<Option<(f64, f64)>>,
        size: RefCell<Option<(f64, f64)>>,
    }

    #[cfg(not(mobile))]
    impl ViewportWindow for FakeWindow {
        fn monitor_width(&self) -> Result<Option<u32>, Box<dyn std::error::Error>> {
            Ok(self.monitor_width)
        }

        fn set_min_size(&self, width: f64, height: f64) -> Result<(), Box<dyn std::error::Error>> {
            *self.min_size.borrow_mut() = Some((width, height));
            Ok(())
        }

        fn set_size(&self, width: f64, height: f64) -> Result<(), Box<dyn std::error::Error>> {
            *self.size.borrow_mut() = Some((width, height));
            Ok(())
        }
    }

    #[cfg(not(mobile))]
    #[test]
    fn it_should_set_the_expected_window_dimensions() {
        let window = FakeWindow {
            monitor_width: Some(2560),
            ..Default::default()
        };

        setup_viewport_for_window(&window, false).expect("setup should succeed");

        assert_eq!(*window.min_size.borrow(), Some((1280.0, 800.0)));
        assert_eq!(*window.size.borrow(), Some((1280.0, 800.0)));
    }

    #[cfg(not(mobile))]
    #[test]
    fn it_should_start_a_dev_build_at_desktop_size_but_allow_phone_size() {
        let window = FakeWindow {
            monitor_width: Some(2560),
            ..Default::default()
        };

        setup_viewport_for_window(&window, true).expect("setup should succeed");

        assert_eq!(*window.min_size.borrow(), Some((360.0, 640.0)));
        assert_eq!(*window.size.borrow(), Some((1280.0, 800.0)));
    }

    #[cfg(not(mobile))]
    #[test]
    fn it_should_use_the_fallback_size_without_a_monitor() {
        let window = FakeWindow::default();

        setup_viewport_for_window(&window, false).expect("setup should succeed");

        assert_eq!(*window.min_size.borrow(), Some((1024.0, 768.0)));
        assert_eq!(*window.size.borrow(), Some((1024.0, 768.0)));
    }
}
