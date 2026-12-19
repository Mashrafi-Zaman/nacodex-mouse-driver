#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod hid_driver;
mod models;
mod storage;
mod strings;
mod ui;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use single_instance::SingleInstance;

use crate::assets::FAVICON_PNG;
use crate::ui::NacodexApp;

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(FAVICON_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

#[cfg(windows)]
fn signal_running_instance_quit() {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE};

    let name: Vec<u16> = "nacodex_2_0_quit_event\0".encode_utf16().collect();
    unsafe {
        let handle = OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr());
        if !handle.is_null() {
            SetEvent(handle);
            CloseHandle(handle);
        }
    }
}

#[cfg(not(windows))]
fn signal_running_instance_quit() {}

#[cfg(windows)]
fn spawn_quit_event_listener(
    quit_flag: Arc<AtomicBool>,
    egui_ctx: Arc<Mutex<Option<egui::Context>>>,
) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};

    let name: Vec<u16> = "nacodex_2_0_quit_event\0".encode_utf16().collect();
    let handle = unsafe { CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()) };
    if handle.is_null() {
        return;
    }
    let handle_addr = handle as usize;
    std::thread::spawn(move || {
        let h = handle_addr as windows_sys::Win32::Foundation::HANDLE;
        unsafe {
            WaitForSingleObject(h, INFINITE);
            CloseHandle(h);
        }
        quit_flag.store(true, Ordering::SeqCst);
        post_close_to_existing_window();
        if let Ok(guard) = egui_ctx.lock() {
            if let Some(ref ctx) = *guard {
                ctx.request_repaint();
            }
        }
    });
}

#[cfg(not(windows))]
fn spawn_quit_event_listener(
    _quit_flag: Arc<AtomicBool>,
    _egui_ctx: Arc<Mutex<Option<egui::Context>>>,
) {
}

#[cfg(windows)]
fn focus_existing_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    let title: Vec<u16> = "NACODEX\0".encode_utf16().collect();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(windows)]
fn post_close_to_existing_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};
    let title: Vec<u16> = "NACODEX\0".encode_utf16().collect();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }
}

#[cfg(not(windows))]
fn post_close_to_existing_window() {}

#[cfg(not(windows))]
fn focus_existing_window() {}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--quit" || a == "/quit") {
        signal_running_instance_quit();
        return Ok(());
    }

    let instance = SingleInstance::new("nacodex_2_0_single_instance").ok();
    if let Some(ref inst) = instance {
        if !inst.is_single() {
            focus_existing_window();
            return Ok(());
        }
    }

    let quit_flag = Arc::new(AtomicBool::new(false));
    let shared_ctx: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));

    spawn_quit_event_listener(Arc::clone(&quit_flag), Arc::clone(&shared_ctx));

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1360.0, 800.0])
        .with_min_inner_size([1180.0, 700.0])
        .with_title("NACODEX");

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "NACODEX",
        options,
        Box::new(move |cc| {
            if let Ok(mut guard) = shared_ctx.lock() {
                *guard = Some(cc.egui_ctx.clone());
            }
            Ok(Box::new(NacodexApp::new(cc, quit_flag)))
        }),
    )
}
