//! Offline compatibility for the host, packaging probe and existing preferences.
//! There is no network transport, installer restore path or background worker.
use crate::native_runtime::Host;
pub use crate::update_state::{InstallError, ReleaseEntry, UpdatePhase, UpdateStatus, Updates};
pub use argus_app::config::PROXY_PRESETS;
use std::{fs, path::Path};
#[cfg(test)]
pub(crate) const REPO: &str = "https://github.com/Ray-lea/Argus";
pub const ONLINE: bool = false;
pub const UPDATED_ARG: &str = "--updated";

/// Whether this image is a portable download rather than the installation:
/// the installed argus.exe, or a copy made from it (an administrator start's,
/// or the Task Manager replacement's), neither of which has the uninstaller
/// beside it. A portable download stays portable wherever it runs, even beside
/// another installation's uninstaller.
fn is_portable(id: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return true;
    };
    let installed = crate::autostart::installed(argus_app::config::product_name());
    let admin_source = argus_service::admin::is_copy(&exe, id)
        .then(|| argus_service::admin::source(id))
        .flatten();
    !installed_image(
        &exe,
        installed.as_deref(),
        admin_source.as_deref(),
        argus_service::taskmgr::is_interface_copy(&exe),
    )
}

/// `exe` is the installed image, a Task Manager interface copy (only an
/// installation sets the replacement up), or an administrator copy of the
/// installed image.
fn installed_image(
    exe: &Path,
    installed: Option<&Path>,
    admin_source: Option<&Path>,
    task_manager_copy: bool,
) -> bool {
    let same = |a: &Path, b: &Path| {
        let full = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        full(a)
            .to_string_lossy()
            .eq_ignore_ascii_case(&full(b).to_string_lossy())
    };
    task_manager_copy
        || installed.is_some_and(|installed| {
            same(exe, installed) || admin_source.is_some_and(|source| same(source, installed))
        })
}

/// Read-only package check, before single-instance routing or a window.
/// Exit 0 means an installed image, 1 a portable one.
pub fn run_mode() -> Option<i32> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    args.first()
        .is_some_and(|a| a == "--argus-updater-check")
        .then(|| {
            if args.len() == 1 {
                i32::from(is_portable(argus_app::config::identifier()))
            } else {
                87
            }
        })
}

pub fn init_updates(identifier: &str, _: bool) -> (Updates, bool) {
    (
        Updates(UpdateStatus {
            state: UpdatePhase::Disabled,
            portable: is_portable(identifier),
            ..Default::default()
        }),
        false,
    )
}

pub fn status(app: &Host) -> UpdateStatus {
    app.updates().0.clone()
}

#[cfg(test)]
mod tests {
    #[test]
    fn offline_even_with_valid_settings() {
        for unread in [false, true] {
            let (updates, worker) =
                super::init_updates("dev.argus.taskmanager.test.offline", unread);
            assert!(!worker);
            assert_eq!(updates.0.state, super::UpdatePhase::Disabled);
        }
    }
}
