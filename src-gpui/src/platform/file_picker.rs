//! Save/open dialogs for CSV and configuration transfers.
//! An elevated dialog must never disable the main HWND or link its thread's
//! input queue to the shell's modal loop. Keep normal ownership otherwise.
use gpui_kit::Window;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, Win32WindowHandle, WindowHandle,
};
use std::{num::NonZeroIsize, path::PathBuf};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM},
        System::Threading::GetCurrentThreadId,
        UI::WindowsAndMessaging::*,
    },
    core::{BOOL, w},
};

pub(crate) const PAWNIO_TITLE: &str = "PawnIO 2.2.0";

// An elevated shell dialog can enter its modal loop without becoming visible.
// Check once on the picker thread itself. Never reveal another dialog, restore
// a minimized window or move focus away from the user's current application.
unsafe extern "system" fn reveal_picker(_: HWND, _: u32, timer: usize, _: u32) {
    unsafe {
        let _ = KillTimer(None, timer);
        let _ = EnumThreadWindows(GetCurrentThreadId(), Some(reveal_if_hidden), LPARAM(0));
    }
}

unsafe extern "system" fn reveal_if_hidden(hwnd: HWND, _: LPARAM) -> BOOL {
    let mut class = [0; 32];
    let mut title = [0; 64];
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() {
            let n = GetClassNameW(hwnd, &mut class) as usize;
            let m = GetWindowTextW(hwnd, &mut title) as usize;
            if class[..n].iter().copied().eq("#32770".encode_utf16())
                && title[..m].iter().copied().eq(PAWNIO_TITLE.encode_utf16())
            {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                return BOOL(0);
            }
        }
    }
    BOOL(1)
}

/// An independent owner for elevated pinned windows and the driver picker. It is created,
/// used and destroyed on the file dialog's own thread.
struct PickerOwner(HWND);

impl PickerOwner {
    fn new(pinned: bool) -> windows::core::Result<Self> {
        // SAFETY: STATIC is a system class. The popup is never shown.
        unsafe {
            CreateWindowExW(
                if pinned {
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW
                } else {
                    WS_EX_TOOLWINDOW
                },
                w!("STATIC"),
                None,
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                None,
                None,
            )
            .map(Self)
        }
    }
}

impl Drop for PickerOwner {
    fn drop(&mut self) {
        // SAFETY: The owner lives on this thread for the entire modal loop.
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

impl HasWindowHandle for PickerOwner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let h = NonZeroIsize::new(self.0.0 as isize).ok_or(HandleError::Unavailable)?;
        // SAFETY: The borrowed handle cannot outlive the owner.
        Ok(unsafe { WindowHandle::borrow_raw(Win32WindowHandle::new(h).into()) })
    }
}

impl HasDisplayHandle for PickerOwner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}

pub(crate) fn start(
    window: &Window,
    elevated: bool,
    pinned: bool,
    dialog: rfd::FileDialog,
    save: bool,
    driver: bool,
) -> std::io::Result<smol::channel::Receiver<Option<PathBuf>>> {
    let dialog = if elevated {
        dialog
    } else {
        dialog.set_parent(window)
    };
    let (tx, rx) = smol::channel::bounded(1);
    std::thread::Builder::new()
        .name("argus-file-picker".into())
        .spawn(move || {
            let owner = (elevated && (pinned || driver))
                .then(|| PickerOwner::new(pinned))
                .transpose();
            let dialog = match &owner {
                Ok(Some(owner)) => dialog.set_parent(owner),
                Ok(None) => dialog,
                Err(err) => {
                    argus_core::diagnostics::warn(
                        "file dialog owner",
                        argus_core::diagnostics::code(err.code().0 as u32),
                    );
                    dialog
                }
            };
            // A thread timer disappears with this dedicated thread if the
            // user closes the picker before the first tick.
            if driver && elevated {
                unsafe {
                    SetTimer(None, 0, 750, Some(reveal_picker));
                }
            }
            let path = if save {
                dialog.save_file()
            } else {
                dialog.pick_file()
            };
            let _ = tx.send_blocking(path);
        })?;
    Ok(rx)
}

#[test]
#[ignore = "creates dialogs on an inactive desktop"]
fn only_the_hidden_pawnio_dialog_is_revealed() {
    use windows::Win32::System::StationsAndDesktops::*;
    use windows::core::PCWSTR;
    let name: Vec<_> = format!("ArgusPickerTest-{}", std::process::id())
        .encode_utf16()
        .chain(Some(0))
        .collect();
    // The test never switches the input desktop or requests administrator rights.
    let desktop = unsafe {
        CreateDesktopW(
            PCWSTR(name.as_ptr()),
            PCWSTR::null(),
            None,
            Default::default(),
            DESKTOP_CREATEWINDOW.0
                | DESKTOP_ENUMERATE.0
                | DESKTOP_READOBJECTS.0
                | DESKTOP_WRITEOBJECTS.0,
            None,
        )
    }
    .unwrap();
    let raw = desktop.0 as usize;
    let result = std::thread::spawn(move || unsafe {
        SetThreadDesktop(HDESK(raw as _)).unwrap();
        let owner = PickerOwner::new(false).unwrap();
        let create = |title: PCWSTR| {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("#32770"),
                title,
                WS_POPUP,
                10,
                10,
                320,
                220,
                Some(owner.0),
                None,
                None,
                None,
            )
            .unwrap()
        };
        let target = create(w!("PawnIO 2.2.0"));
        let unrelated = create(w!("Other"));
        assert!(!IsWindowVisible(target).as_bool());
        let _ = EnumThreadWindows(GetCurrentThreadId(), Some(reveal_if_hidden), LPARAM(0));
        assert!(IsWindowVisible(target).as_bool());
        assert!(!IsWindowVisible(unrelated).as_bool());
        assert!(!IsWindowVisible(owner.0).as_bool());
        DestroyWindow(target).unwrap();
        DestroyWindow(unrelated).unwrap();
    })
    .join();
    let _ = unsafe { CloseDesktop(desktop) };
    result.unwrap();
}
