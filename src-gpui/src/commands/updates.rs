use crate::native_runtime::Host;
use crate::settings::{SettingsView, UpdateChannel, UpdateRoute};
use crate::updater::{self, UpdateStatus};

pub fn update_status(app: &Host) -> UpdateStatus {
    updater::status(app)
}

pub fn check_update(app: &Host) -> UpdateStatus {
    updater::status(app)
}

pub fn install_update(_: &Host) -> Result<(), updater::InstallError> {
    Err(updater::InstallError::failed(argus_core::tr!(
        "updater.nothingReady"
    )))
}

pub fn set_update_settings(
    _: &Host,
    _: bool,
    _: UpdateChannel,
    _: UpdateRoute,
    _: String,
) -> Result<SettingsView, String> {
    Err(argus_core::tr!("updater.nothingReady"))
}

pub fn open_release_page(_: String) -> Result<(), String> {
    open_homepage()
}

/// Only allow compiled-in topics under the portable bundle. Never pass an
/// arbitrary page, external URL or user input to the shell.
fn local_help(topic: &str) -> Result<(), String> {
    let missing = || argus_core::tr!("host.fileMissing");
    let exe = std::env::current_exe().map_err(|_| missing())?;
    let base = exe.parent().ok_or_else(missing)?;
    if argus_core::meta::is_remote_path(&base.to_string_lossy()) {
        return Err(missing());
    }
    let (page, fragment) = topic.split_once('#').unwrap_or((topic, ""));
    let relative = page.strip_prefix("docs/guide/").ok_or_else(missing)?;
    let mut path = base.join("help");
    for part in std::path::Path::new(relative).components() {
        let std::path::Component::Normal(name) = part else {
            return Err(missing());
        };
        path.push(name);
    }
    path.set_extension("html");
    if !path.is_file() {
        path = base.join("help/README.html");
    }
    let actual = path.canonicalize().map_err(|_| missing())?;
    if !actual.starts_with(base.canonicalize().map_err(|_| missing())?.join("help")) {
        return Err(missing());
    }
    let mut url = url::Url::from_file_path(path).map_err(|_| missing())?;
    if !fragment.is_empty() {
        url.set_fragment(Some(fragment));
    }
    crate::shell::open_url(url.as_str())
}

pub fn open_sensor_driver_page() -> Result<(), String> {
    local_help("docs/guide/settings/kernel-sensors.md")
}

pub fn open_homepage() -> Result<(), String> {
    local_help("docs/guide/README.md")
}

pub fn open_project_page(page: String) -> Result<(), String> {
    match page.as_str() {
        "ai" | "ai-access" => local_help("docs/guide/settings/ai-access.md"),
        _ => open_homepage(),
    }
}

pub fn open_help(help: crate::help::Help) -> Result<(), String> {
    local_help(help.section())
}

pub use open_homepage as open_repository;
pub use open_homepage as open_download_page;
pub use open_homepage as open_latest_release;
