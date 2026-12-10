//! Lectures Windows : fenêtre active, client PoE 2, curseur. Pas d'injection.

use crate::detect::is_poe2_client;
use std::path::Path;
use std::path::PathBuf;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows::core::BOOL;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetCursorPos, GetForegroundWindow, GetShellWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowTextW, GetAncestor, GetWindowThreadProcessId, IsWindowVisible, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, GA_ROOT, GWL_EXSTYLE, HWND_NOTOPMOST, HWND_TOPMOST,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT,
};
use windows::core::PWSTR;

pub fn pick_json_dir(owner: Option<isize>) -> Result<Option<PathBuf>, String> {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FileOpenDialog, IFileOpenDialog, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, SIGDN_FILESYSPATH,
    };
    use windows::core::w;
    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = (|| {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                    .map_err(|error| error.to_string())?;
            let filter = [COMDLG_FILTERSPEC {
                pszName: w!("JSON"),
                pszSpec: w!("*.json"),
            }];
            dialog
                .SetFileTypes(&filter)
                .map_err(|error| error.to_string())?;
            dialog
                .SetFileTypeIndex(1)
                .map_err(|error| error.to_string())?;
            dialog
                .SetOptions(FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST)
                .map_err(|error| error.to_string())?;
            let owner = owner.and_then(hwnd_from);
            if dialog.Show(owner).is_err() {
                return Ok(None);
            }
            let item = dialog.GetResult().map_err(|error| error.to_string())?;
            let name = item
                .GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|error| error.to_string())?;
            let path = name.to_string().map_err(|error| error.to_string())?;
            CoTaskMemFree(Some(name.0 as *const core::ffi::c_void));
            let file = PathBuf::from(path);
            let Some(dir) = file.parent() else {
                return Err("dossier introuvable".to_string());
            };
            Ok(Some(dir.to_path_buf()))
        })();
        if started {
            CoUninitialize();
        }
        result
    }
}

pub fn enable_window(hwnd_bits: isize) {
    let Some(hwnd) = hwnd_from(hwnd_bits) else {
        return;
    };
    unsafe {
        let _ = EnableWindow(hwnd, 1);
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnableWindow(hwnd: HWND, enable: i32) -> i32;
}

pub fn cursor_pos() -> (i32, i32) {
    let mut point = windows::Win32::Foundation::POINT::default();
    let _ = unsafe { GetCursorPos(&mut point) };
    (point.x, point.y)
}

pub fn left_button_down() -> bool {
    let state = unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON.0)) };
    state < 0
}

pub fn root_hwnd(bits: isize) -> isize {
    let Some(hwnd) = hwnd_from(bits) else {
        return bits;
    };
    let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
    if root.0.is_null() {
        bits
    } else {
        root.0 as isize
    }
}

pub fn foreground_hwnd() -> Option<isize> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        None
    } else {
        Some(hwnd.0 as isize)
    }
}

pub fn describe(hwnd_bits: isize) -> Option<(String, String, String)> {
    let hwnd = hwnd_from(hwnd_bits)?;
    let title = window_title(hwnd);
    let (name, path) = process_image(hwnd)?;
    Some((name, path, title))
}

pub fn is_client(hwnd_bits: isize) -> bool {
    let Some((name, path, title)) = describe(hwnd_bits) else {
        return false;
    };
    is_poe2_client(&name, &path, &title)
}

pub fn focus_client() -> bool {
    let Some(hwnd) = find_client_hwnd() else {
        return false;
    };
    unsafe { SetForegroundWindow(hwnd) }.as_bool()
}

pub fn focus_shell() {
    let shell = unsafe { GetShellWindow() };
    if !shell.0.is_null() {
        let _ = unsafe { SetForegroundWindow(shell) };
    }
}

pub fn client_anchor() -> Option<(i32, i32)> {
    let hwnd = find_client_hwnd()?;
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
    Some((
        rect.left + (rect.right - rect.left) / 2,
        rect.top + (rect.bottom - rect.top) / 2,
    ))
}

pub fn client_install_dir() -> Option<std::path::PathBuf> {
    let hwnd = find_client_hwnd()?;
    let (_name, path) = process_image(hwnd)?;
    let mut dir = std::path::PathBuf::from(path);
    if !dir.pop() {
        return None;
    }
    if dir.join("logs").join("Client.txt").is_file() {
        Some(dir)
    } else {
        None
    }
}

pub fn show_no_activate(hwnd_bits: isize) {
    let Some(hwnd) = hwnd_from(hwnd_bits) else {
        return;
    };
    let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
}

pub fn move_no_activate(hwnd_bits: isize, x: i32, y: i32) {
    let Some(hwnd) = hwnd_from(hwnd_bits) else {
        return;
    };
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            None,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
}

pub fn size_no_activate(hwnd_bits: isize, x: i32, y: i32, width: i32, height: i32) {
    let Some(hwnd) = hwnd_from(hwnd_bits) else {
        return;
    };
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            None,
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
}

pub fn hide_in_place(hwnd_bits: isize) {
    let Some(hwnd) = hwnd_from(hwnd_bits) else {
        return;
    };
    let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
}

pub fn exstyle_pass_through(exstyle: isize, pass: bool) -> isize {
    let transparent = WS_EX_TRANSPARENT.0 as isize;
    if pass {
        exstyle | transparent
    } else {
        exstyle & !transparent
    }
}

pub fn set_pass_through(hwnd_bits: isize, pass: bool) {
    let Some(hwnd) = hwnd_from(hwnd_bits) else {
        return;
    };
    unsafe {
        let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let next = exstyle_pass_through(current, pass);
        if next == current {
            return;
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
    }
}

pub fn exstyle_topmost(exstyle: isize, on: bool) -> isize {
    let topmost = WS_EX_TOPMOST.0 as isize;
    if on {
        exstyle | topmost
    } else {
        exstyle & !topmost
    }
}

pub fn set_topmost(hwnd_bits: isize, on: bool) {
    let Some(hwnd) = hwnd_from(hwnd_bits) else {
        return;
    };
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
        return;
    }
    let current = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    if exstyle_topmost(current, on) == current {
        return;
    }
    let insert_after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            Some(insert_after),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

fn find_client_hwnd() -> Option<HWND> {
    let mut hwnds = Vec::new();
    let pointer = &mut hwnds as *mut Vec<HWND>;
    let _ = unsafe { EnumWindows(Some(enum_windows), LPARAM(pointer as isize)) };
    hwnds.into_iter().find(|hwnd| {
        let title = window_title(*hwnd);
        let Some((name, path)) = process_image(*hwnd) else {
            return false;
        };
        is_poe2_client(&name, &path, &title)
    })
}

unsafe extern "system" fn enum_windows(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if unsafe { IsWindowVisible(hwnd) }.as_bool() {
        let list = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
        list.push(hwnd);
    }
    BOOL(1)
}

fn window_title(hwnd: HWND) -> String {
    let mut buffer = [0u16; 512];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buffer) };
    if copied <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buffer[..copied as usize])
}

fn process_image(hwnd: HWND) -> Option<(String, String)> {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 {
        return None;
    }
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    let query = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
    };
    let _ = unsafe { CloseHandle(handle) };
    query.ok()?;
    let path = String::from_utf16_lossy(&buffer[..length as usize]);
    let name = Path::new(&path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_string();
    Some((name, path))
}

fn hwnd_from(bits: isize) -> Option<HWND> {
    if bits == 0 {
        None
    } else {
        Some(HWND(bits as *mut core::ffi::c_void))
    }
}

#[cfg(test)]
mod tests {
    use super::exstyle_pass_through;
    use super::exstyle_topmost;

    #[test]
    fn pass_through_toggles_only_transparent() {
        let topmost = 0x8;
        let open = exstyle_pass_through(topmost, false);
        assert_eq!(open, topmost);
        let closed = exstyle_pass_through(open, true);
        assert_eq!(closed, topmost | 0x20);
        assert_eq!(exstyle_pass_through(closed, false), topmost);
    }

    #[test]
    fn topmost_bit_changes_only_when_needed() {
        let topmost = 0x8;
        let layered = topmost | 0x20;
        assert_eq!(exstyle_topmost(layered, true), layered);
        assert_eq!(exstyle_topmost(0x20, true), layered);
        assert_eq!(exstyle_topmost(layered, false), 0x20);
    }
}
