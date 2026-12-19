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
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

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

fn load_tray_icon() -> Option<Icon> {
    let img = image::load_from_memory(FAVICON_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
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

    let tray_show_flag = Arc::new(AtomicBool::new(false));
    let tray_quit_flag = Arc::new(AtomicBool::new(false));
    let shared_ctx: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));

    spawn_quit_event_listener(Arc::clone(&tray_quit_flag), Arc::clone(&shared_ctx));

    // Setup English-only tray menu
    let tray_menu = Menu::new();
    let show_item = MenuItem::new("Show Window", true, None);
    let quit_item = MenuItem::new("Quit", true, None);
    let show_id = show_item.id().clone();
    let quit_id = quit_item.id().clone();
    let _ = tray_menu.append(&show_item);
    let _ = tray_menu.append(&quit_item);

    let _tray_icon = load_tray_icon().and_then(|icon| {
        TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("NACODEX")
            .with_icon(icon)
            .build()
            .ok()
    });

    {
        let show_flag = Arc::clone(&tray_show_flag);
        let quit_flag = Arc::clone(&tray_quit_flag);
        let ctx_ref = Arc::clone(&shared_ctx);
        std::thread::spawn(move || loop {
            let mut wake = false;
            if let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == show_id {
                    show_flag.store(true, Ordering::SeqCst);
                    focus_existing_window();
                    wake = true;
                } else if event.id == quit_id {
                    quit_flag.store(true, Ordering::SeqCst);
                    post_close_to_existing_window();
                    wake = true;
                }
            }
            if let Ok(
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
                | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                },
            ) = TrayIconEvent::receiver().try_recv()
            {
                show_flag.store(true, Ordering::SeqCst);
                focus_existing_window();
                wake = true;
            }
            if wake {
                if let Ok(guard) = ctx_ref.lock() {
                    if let Some(ref ctx) = *guard {
                        ctx.request_repaint();
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        });
    }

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
            Ok(Box::new(NacodexApp::new(cc, tray_show_flag, tray_quit_flag)))
        }),
    )
}
