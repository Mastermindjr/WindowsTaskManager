//! Offline, pinned PawnIO package supplied by the user.
//! Whole-file SHA-256 also covers bytes outside Authenticode's signed ranges.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::sync::OnceLock;

use super::{PACKAGE_INVALID, SIGNATURE_INVALID};
use crate::util::{Result, io, wide};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::WinTrust::*;
use windows::Win32::Storage::FileSystem::{FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ};
use windows::core::PCWSTR;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    version: String,
    #[serde(rename = "url")]
    _source: String,
    size: u64,
    sha256: String,
}

pub(super) fn manifest() -> &'static Manifest {
    static VALUE: OnceLock<Manifest> = OnceLock::new();
    VALUE.get_or_init(|| {
        serde_json::from_str(include_str!("../../vendor/pawnio/installer.json"))
            .expect("embedded PawnIO installer manifest")
    })
}

pub(super) fn legacy_manifest() -> &'static Manifest {
    static VALUE: OnceLock<Manifest> = OnceLock::new();
    VALUE.get_or_init(|| {
        serde_json::from_str(include_str!("../../vendor/pawnio/legacy-installer.json"))
            .expect("embedded legacy PawnIO installer manifest")
    })
}

fn check_bytes(bytes: &[u8], expected: &Manifest) -> Result<()> {
    if bytes.len() as u64 != expected.size {
        argus_core::diagnostics::warn(
            "PawnIO package length",
            format!(
                "version={}; expected={}; actual={}",
                expected.version,
                expected.size,
                bytes.len()
            ),
        );
        return Err(PACKAGE_INVALID);
    }
    let digest = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if digest != expected.sha256 {
        argus_core::diagnostics::warn(
            "PawnIO package digest",
            format!(
                "version={}; expected={}; actual={digest}",
                expected.version, expected.sha256
            ),
        );
        return Err(PACKAGE_INVALID);
    }
    Ok(())
}

/// Read only the pinned package beside the executable. The staging code
/// verifies Authenticode and pins the staged file before any launch.
pub(super) fn download(expected: &Manifest) -> Result<Vec<u8>> {
    let exe = std::env::current_exe().map_err(io)?;
    let dir = exe.parent().ok_or(PACKAGE_INVALID)?;
    if argus_core::meta::is_remote_path(&dir.to_string_lossy()) {
        return Err(PACKAGE_INVALID);
    }
    let path = dir.join(format!("PawnIO-{}.exe", expected.version));
    read_local(&path, expected)
}

pub(super) fn read_local(path: &Path, expected: &Manifest) -> Result<Vec<u8>> {
    use std::os::windows::fs::MetadataExt;
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    let mut parts = path.components();
    if !matches!(parts.next(), Some(std::path::Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)))
        || !path.is_absolute()
        || argus_core::meta::is_remote_path(&path.to_string_lossy())
        || path.to_string_lossy()[2..].contains(':')
    {
        return Err(PACKAGE_INVALID);
    }
    for part in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
        let attr = std::fs::symlink_metadata(part)
            .map_err(|_| super::DOWNLOAD_FAILED)?
            .file_attributes();
        if attr & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
            return Err(PACKAGE_INVALID);
        }
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(path)
        .map_err(|_| super::DOWNLOAD_FAILED)?;
    let mut bytes = Vec::new();
    file.take(expected.size + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    check_bytes(&bytes, expected)?;
    Ok(bytes)
}

#[cfg(test)]
#[test]
fn rejects_nonlocal_or_ambiguous_packages_before_open() {
    for name in [
        r"relative.exe",
        r"\\example.invalid\test\driver.exe",
        r"\\.\pipe\demo",
        r"C:\a.exe:stream",
    ] {
        assert_eq!(
            read_local(Path::new(name), manifest()),
            Err(PACKAGE_INVALID)
        );
    }
}

/// Pin the verified executable against replacement until its process exits.
pub(super) fn verify(path: &Path, expected: &Manifest) -> Result<File> {
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(path)
        .map_err(io)?;
    if file.metadata().map_err(io)?.len() != expected.size {
        return Err(PACKAGE_INVALID);
    }
    let mut bytes = Vec::with_capacity(expected.size as usize);
    (&file)
        .take(expected.size + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    check_bytes(&bytes, expected)?;
    file.rewind().map_err(io)?;
    let name = wide(&path.to_string_lossy());
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(name.as_ptr()),
        hFile: HANDLE(file.as_raw_handle()),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let result = unsafe {
        WinVerifyTrust(
            HWND(std::ptr::null_mut()),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast(),
        )
    };
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        WinVerifyTrust(
            HWND(std::ptr::null_mut()),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast(),
        );
    }
    if result != 0 {
        argus_core::diagnostics::warn(
            "PawnIO WinVerifyTrust",
            format!(
                "{}; path={}",
                argus_core::diagnostics::code(result as u32),
                argus_core::diagnostics::path(path)
            ),
        );
        return Err(SIGNATURE_INVALID);
    }
    Ok(file)
}

pub(super) fn version() -> &'static str {
    &manifest().version
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_the_pinned_sha256_for_unchanged_bytes() {
        let expected = Manifest {
            version: "test".into(),
            _source: "https://example.invalid/setup.exe".into(),
            size: 3,
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
        };
        assert!(check_bytes(b"abc", &expected).is_ok());
        assert!(check_bytes(b"abd", &expected).is_err());
    }

    #[test]
    fn rejects_truncation_and_same_size_replacement() {
        for expected in [manifest(), legacy_manifest()] {
            assert!(check_bytes(&[], expected).is_err());
            assert!(check_bytes(&vec![0; expected.size as usize], expected).is_err());
            assert_eq!(expected.sha256.len(), 64);
            assert!(expected.size < 16 * 1024 * 1024);
            assert!(expected._source.starts_with("https://github.com/namazso/"));
        }
    }
}
