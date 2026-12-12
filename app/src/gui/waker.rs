use eframe::CreationContext;

/// Makes a hidden window run its update loop.
///
/// Windows doesn't deliver the paint messages requested by `winit` while a window is hidden, so without
/// an extra push `eframe` never gets to process the command that would make it visible again.
/// See <https://github.com/4JX/L5P-Keyboard-RGB/issues/181>
#[derive(Clone, Copy, Default)]
pub struct WindowWaker {
    #[cfg(target_os = "windows")]
    hwnd: Option<isize>,
}

impl WindowWaker {
    #[cfg(target_os = "windows")]
    pub fn new(cc: &CreationContext<'_>) -> Self {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};

        let hwnd = match cc.window_handle().map(|handle| handle.as_raw()) {
            Ok(RawWindowHandle::Win32(handle)) => Some(handle.hwnd.get()),
            _ => None,
        };

        Self { hwnd }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn new(_cc: &CreationContext<'_>) -> Self {
        Self::default()
    }

    /// Safe to call from any thread, does nothing outside of Windows
    pub fn wake(self) {
        #[cfg(target_os = "windows")]
        if let Some(hwnd) = self.hwnd {
            use winapi::um::winuser::{PostMessageW, WM_PAINT};

            unsafe { PostMessageW(hwnd as _, WM_PAINT, 0, 0) };
        }
    }
}
