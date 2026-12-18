//! Native Windows System Tray icon & menu for Orbiter Harness (zero external crates).
//! Lets Orbiter Harness stay running in the background when the window is closed,
//! keeping the local HTTP/SSE server and Chrome extension bridge alive.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ShowWindow,
    ToggleWindow,
    OpenInBrowser,
    Quit,
}

#[cfg(windows)]
mod imp {
    use super::TrayAction;
    use std::ffi::c_void;
    use std::sync::OnceLock;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
        DestroyIcon, DestroyMenu, DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW,
        PostQuitMessage, RegisterClassW, SetForegroundWindow, TrackPopupMenu, TranslateMessage,
        HICON, ICONINFO, IDI_APPLICATION, MF_SEPARATOR, MF_STRING, MSG, TPM_BOTTOMALIGN,
        TPM_LEFTALIGN, WM_COMMAND, WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP,
        WM_USER, WNDCLASSW,
    };

    const WM_TRAYICON: u32 = WM_USER + 42;
    const TRAY_UID: u32 = 1001;
    const CMD_SHOW: usize = 2001;
    const CMD_OPEN_WEB: usize = 2002;
    const CMD_QUIT: usize = 2003;

    type TrayCallback = Box<dyn Fn(TrayAction) + Send + Sync + 'static>;
    static CALLBACK: OnceLock<TrayCallback> = OnceLock::new();

    /// Create a crisp 32x32 Orbiter ring icon in memory (BGRA DIB + mask) so no external .ico is required.
    unsafe fn create_orbiter_icon() -> HICON {
        const SIZE: i32 = 32;
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE,
                biHeight: -SIZE, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits: *mut c_void = std::ptr::null_mut();
        let color_bmp = match CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) {
            Ok(b) if !bits.is_null() => b,
            _ => return LoadIconW(None, IDI_APPLICATION).unwrap_or_default(),
        };

        let pixels = std::slice::from_raw_parts_mut(bits as *mut u8, (SIZE * SIZE * 4) as usize);
        let cx = 15.5_f32;
        let cy = 15.5_f32;

        for y in 0..SIZE {
            for x in 0..SIZE {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                let idx = ((y * SIZE + x) * 4) as usize;

                // Rounded dark badge (#0D0F12) + Orbiter accent ring (#6489F5) + bright core (#E8ECF2)
                let (r, g, b, a) = if dist <= 4.2 {
                    (0xE8, 0xEC, 0xF2, 0xFF) // inner core
                } else if (8.2..=11.8).contains(&dist) {
                    (0x64, 0x89, 0xF5, 0xFF) // orbital ring
                } else if dist <= 14.5 {
                    (0x0D, 0x0F, 0x12, 0xFF) // dark surface
                } else if dist <= 15.5 {
                    (0x29, 0x2F, 0x38, 0xCC) // subtle border
                } else {
                    (0, 0, 0, 0)
                };

                // BGRA premultiplied
                pixels[idx] = b;
                pixels[idx + 1] = g;
                pixels[idx + 2] = r;
                pixels[idx + 3] = a;
            }
        }

        let mask_bmp = CreateBitmap(SIZE, SIZE, 1, 1, None);
        let icon_info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };

        let icon = CreateIconIndirect(&icon_info)
            .unwrap_or_else(|_| LoadIconW(None, IDI_APPLICATION).unwrap_or_default());

        let _ = DeleteObject(HGDIOBJ(color_bmp.0));
        let _ = DeleteObject(HGDIOBJ(mask_bmp.0));
        icon
    }

    unsafe fn show_context_menu(hwnd: HWND) {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(menu, MF_STRING, CMD_SHOW, w!("Open Orbiter Harness"));
        let _ = AppendMenuW(menu, MF_STRING, CMD_OPEN_WEB, w!("Open in Browser"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT, w!("Quit Orbiter Harness"));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_BOTTOMALIGN | TPM_LEFTALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_TRAYICON => {
                let ev = (lparam.0 & 0xFFFF) as u32;
                match ev {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                        if let Some(cb) = CALLBACK.get() {
                            cb(TrayAction::ToggleWindow);
                        }
                    }
                    WM_RBUTTONUP => {
                        show_context_menu(hwnd);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let id = wparam.0 & 0xFFFF;
                if let Some(cb) = CALLBACK.get() {
                    match id {
                        CMD_SHOW => cb(TrayAction::ShowWindow),
                        CMD_OPEN_WEB => cb(TrayAction::OpenInBrowser),
                        CMD_QUIT => {
                            cb(TrayAction::Quit);
                            PostQuitMessage(0);
                        }
                        _ => {}
                    }
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub fn spawn_tray<F>(tooltip: String, on_action: F)
    where
        F: Fn(TrayAction) + Send + Sync + 'static,
    {
        let _ = CALLBACK.set(Box::new(on_action));

        std::thread::spawn(move || unsafe {
            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            let class_name = w!("OrbiterHarnessTrayClass");

            let wc = WNDCLASSW {
                lpfnWndProc: Some(tray_wnd_proc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&wc);

            let Ok(hwnd) = CreateWindowExW(
                Default::default(),
                class_name,
                w!("Orbiter Harness Tray"),
                Default::default(),
                0,
                0,
                0,
                0,
                None,
                None,
                hinstance,
                None,
            ) else {
                return;
            };

            let icon = create_orbiter_icon();
            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: TRAY_UID,
                uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                uCallbackMessage: WM_TRAYICON,
                hIcon: icon,
                ..Default::default()
            };

            let wide_tip: Vec<u16> = tooltip.encode_utf16().take(127).collect();
            for (i, ch) in wide_tip.into_iter().enumerate() {
                nid.szTip[i] = ch;
            }

            let _ = Shell_NotifyIconW(NIM_ADD, &nid);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            let _ = DestroyIcon(icon);
        });
    }
}

#[cfg(not(windows))]
mod imp {
    use super::TrayAction;
    pub fn spawn_tray<F>(_tooltip: String, _on_action: F)
    where
        F: Fn(TrayAction) + Send + Sync + 'static,
    {
    }
}

pub use imp::spawn_tray;
