//! OS별 처리: 바탕화면 레벨 유지, 둥근 모서리, 작업표시줄/Dock 숨김

use winit::window::Window;

/// 창을 만든 직후(그리고 크기/배율이 바뀔 때) 호출
pub fn setup(window: &Window, radius_logical: f64) {
    imp::setup(window, radius_logical);
}

/// 다른 창 뒤(바탕화면 바로 위)로 보낸다
pub fn send_to_bottom(window: &Window) {
    imp::send_to_bottom(window);
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::window::Window;

    fn hwnd(window: &Window) -> Option<HWND> {
        match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
            _ => None,
        }
    }

    pub fn setup(window: &Window, radius_logical: f64) {
        let Some(h) = hwnd(window) else { return };
        let sz = window.inner_size();
        let d = (radius_logical * 2.0 * window.scale_factor()).round() as i32;
        unsafe {
            let rgn = CreateRoundRectRgn(0, 0, sz.width as i32 + 1, sz.height as i32 + 1, d, d);
            // 성공하면 시스템이 rgn을 소유한다
            SetWindowRgn(h, rgn, 1);
        }
        send_to_bottom(window);
    }

    pub fn send_to_bottom(window: &Window) {
        let Some(h) = hwnd(window) else { return };
        unsafe {
            SetWindowPos(h, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::window::Window;

    pub fn setup(window: &Window, radius_logical: f64) {
        let Ok(handle) = window.window_handle() else { return };
        let RawWindowHandle::AppKit(h) = handle.as_raw() else { return };
        unsafe {
            let view: &AnyObject = h.ns_view.cast().as_ref();
            let win: *mut AnyObject = msg_send![view, window];
            if let Some(win) = win.as_ref() {
                let _: () = msg_send![win, setOpaque: Bool::NO];
                if let Some(cls) = AnyClass::get(c"NSColor") {
                    let clear: *mut AnyObject = msg_send![cls, clearColor];
                    let _: () = msg_send![win, setBackgroundColor: clear];
                }
                let _: () = msg_send![win, setHasShadow: Bool::NO];
                // 모든 데스크톱(Spaces)에 표시 | 고정 | Cmd+` 순환 제외
                let behavior: usize = (1 << 0) | (1 << 4) | (1 << 6);
                let _: () = msg_send![win, setCollectionBehavior: behavior];
            }
            let _: () = msg_send![view, setWantsLayer: Bool::YES];
            let layer: *mut AnyObject = msg_send![view, layer];
            if let Some(layer) = layer.as_ref() {
                let _: () = msg_send![layer, setCornerRadius: radius_logical];
                let _: () = msg_send![layer, setMasksToBounds: Bool::YES];
            }
        }
    }

    // macOS는 winit의 AlwaysOnBottom 레벨(일반 창 - 1)로 충분하다
    pub fn send_to_bottom(_window: &Window) {}
}

#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    use winit::window::Window;
    pub fn setup(_window: &Window, _radius_logical: f64) {}
    pub fn send_to_bottom(_window: &Window) {}
}
