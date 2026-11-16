use crate::model::KeyboardFeedback;
use eframe::egui::{self, Color32, CornerRadius, Stroke, StrokeKind};
use std::{
    cell::Cell,
    ptr,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::InvalidateRect,
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, WM_CHAR, WM_NCDESTROY, WM_SYSCHAR,
        },
    },
};

thread_local! {
    static MODE: Cell<KeyboardFeedback> = const { Cell::new(KeyboardFeedback::SystemSound) };
    static STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
}

impl KeyboardFeedback {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::SystemSound => "系统提示音",
            Self::Shake => "震动特效",
            Self::Silent => "静音",
        }
    }
}

pub(super) fn install(window: usize, mode: KeyboardFeedback) -> Result<(), String> {
    set_mode(mode);
    // Called on the UI thread, which owns the Clibo window.
    if unsafe { SetWindowSubclass(window as HWND, Some(window_proc), 0, 0) } == 0 {
        return Err("无法应用键盘提示设置".into());
    }
    Ok(())
}

pub(super) fn set_mode(mode: KeyboardFeedback) {
    MODE.set(mode);
}

pub(super) fn preview(ctx: &egui::Context) {
    STARTED.set(Some(Instant::now()));
    ctx.request_repaint();
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    key: WPARAM,
    flags: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    if message == WM_NCDESTROY {
        unsafe { RemoveWindowSubclass(window, Some(window_proc), id) };
    }
    let mode = MODE.get();
    // Keep Alt+Space (the window menu) and Escape in the native system path.
    let alt_character = message == WM_SYSCHAR && flags & (1 << 29) != 0 && !matches!(key, 32 | 27);
    if mode != KeyboardFeedback::SystemSound && alt_character {
        // Winit combines this character with the preceding keydown event. Feed it
        // WM_CHAR so it can finish the key event without the system menu beep.
        if mode == KeyboardFeedback::Shake && flags & (1 << 30) == 0 {
            STARTED.set(Some(Instant::now()));
            unsafe { InvalidateRect(window, ptr::null(), 0) };
        }
        return unsafe { DefSubclassProc(window, WM_CHAR, key, flags) };
    }
    unsafe { DefSubclassProc(window, message, key, flags) }
}

pub(super) fn paint(ctx: &egui::Context, accent: Color32, radius: u8) {
    let Some(started) = STARTED.get() else {
        return;
    };
    let progress = started.elapsed().as_secs_f32() / 0.18;
    if progress >= 1. {
        STARTED.set(None);
        return;
    }
    let mut animate = 0i32;
    let motion_enabled = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut animate as *mut i32).cast(),
            0,
        )
    } != 0
        && animate != 0;
    let offset = if motion_enabled {
        ctx.request_repaint_after(Duration::from_millis(16));
        3. * (1. - progress).powi(2) * (progress * 4. * std::f32::consts::PI).sin()
    } else {
        ctx.request_repaint_after(Duration::from_secs_f32((1. - progress) * 0.18));
        0.
    };
    let rect = ctx
        .content_rect()
        .shrink(5.)
        .translate(egui::vec2(offset, 0.));
    let color = if motion_enabled {
        accent.gamma_multiply(1. - progress)
    } else {
        accent
    };
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("keyboard-feedback"),
    ))
    .rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(2., color),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SendMessageW, HWND_MESSAGE,
    };

    unsafe extern "system" fn observe_character(
        window: HWND,
        message: u32,
        key: WPARAM,
        flags: LPARAM,
        _: usize,
        _: usize,
    ) -> LRESULT {
        if matches!(message, WM_CHAR | WM_SYSCHAR) {
            return message as LRESULT;
        }
        unsafe { DefSubclassProc(window, message, key, flags) }
    }

    #[test]
    fn feedback_modes_route_alt_characters_without_consuming_native_menu_keys() {
        let class: Vec<u16> = "STATIC".encode_utf16().chain(Some(0)).collect();
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            )
        };
        assert!(!window.is_null());
        assert_ne!(
            unsafe { SetWindowSubclass(window, Some(observe_character), 0, 0) },
            0
        );
        install(window as usize, KeyboardFeedback::SystemSound).unwrap();

        let send_alt = |key| unsafe { SendMessageW(window, WM_SYSCHAR, key, 1 << 29) as u32 };
        let audible = send_alt(b'a' as WPARAM);
        set_mode(KeyboardFeedback::Silent);
        let silent = send_alt(b'a' as WPARAM);
        let native_menu = send_alt(b' ' as WPARAM);
        let silent_shook = STARTED.get().is_some();
        set_mode(KeyboardFeedback::Shake);
        let visual = send_alt(b'a' as WPARAM);
        let visual_shook = STARTED.take().is_some();
        unsafe { DestroyWindow(window) };

        assert_eq!(audible, WM_SYSCHAR);
        assert_eq!(silent, WM_CHAR);
        assert_eq!(native_menu, WM_SYSCHAR);
        assert!(!silent_shook);
        assert_eq!(visual, WM_CHAR);
        assert!(visual_shook);
    }
}
