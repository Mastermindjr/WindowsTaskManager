//! English troubleshooting links for every UI language.
//! Keep published headings stable. The documentation linter checks each path.

/// A section of the guide that tells how to resolve an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Help {
    /// A protected folder failed the check, for a reason not told.
    Folders,
    FolderWritable,
    FolderOwner,
    FolderLink,
    FolderPermissions,
    /// A file or folder inside a protected folder failed the check.
    FolderItems,
    /// Windows denied the elevated helper access (5).
    AccessDenied,
    StandardAccount,
    TaskRejected,
    AdminRepair,
    OtherOwner,
    ForeignService,
    ServiceStart,
    ServiceDamaged,
    ServiceUpdate,
    SensorDevice,
    TaskmgrConflict,
    TaskmgrRegistry,
    TaskmgrBusy,
}

impl Help {
    pub const ALL: [Help; 19] = [
        Self::Folders,
        Self::FolderWritable,
        Self::FolderOwner,
        Self::FolderLink,
        Self::FolderPermissions,
        Self::FolderItems,
        Self::AccessDenied,
        Self::StandardAccount,
        Self::TaskRejected,
        Self::AdminRepair,
        Self::OtherOwner,
        Self::ForeignService,
        Self::ServiceStart,
        Self::ServiceDamaged,
        Self::ServiceUpdate,
        Self::SensorDevice,
        Self::TaskmgrConflict,
        Self::TaskmgrRegistry,
        Self::TaskmgrBusy,
    ];

    /// The name test controls and step files use.
    pub fn name(self) -> &'static str {
        match self {
            Self::Folders => "folders",
            Self::FolderWritable => "folderWritable",
            Self::FolderOwner => "folderOwner",
            Self::FolderLink => "folderLink",
            Self::FolderPermissions => "folderPermissions",
            Self::FolderItems => "folderItems",
            Self::AccessDenied => "accessDenied",
            Self::StandardAccount => "standardAccount",
            Self::TaskRejected => "taskRejected",
            Self::AdminRepair => "adminRepair",
            Self::OtherOwner => "otherOwner",
            Self::ForeignService => "foreignService",
            Self::ServiceStart => "serviceStart",
            Self::ServiceDamaged => "serviceDamaged",
            Self::ServiceUpdate => "serviceUpdate",
            Self::SensorDevice => "sensorDevice",
            Self::TaskmgrConflict => "taskmgrConflict",
            Self::TaskmgrRegistry => "taskmgrRegistry",
            Self::TaskmgrBusy => "taskmgrBusy",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|help| help.name() == name)
    }

    pub(crate) fn section(self) -> &'static str {
        match self {
            Self::Folders => "docs/guide/troubleshooting.md#folder-permissions",
            Self::FolderWritable => {
                "docs/guide/troubleshooting.md#a-folder-is-writable-by-other-accounts"
            }
            Self::FolderOwner => "docs/guide/troubleshooting.md#the-folder-has-the-wrong-owner",
            Self::FolderLink => {
                "docs/guide/troubleshooting.md#the-folder-is-a-symbolic-link-or-junction"
            }
            Self::FolderPermissions => {
                "docs/guide/troubleshooting.md#the-folder-has-no-valid-permissions"
            }
            Self::FolderItems => {
                "docs/guide/troubleshooting.md#files-or-subfolders-have-unsafe-permissions"
            }
            Self::AccessDenied => "docs/guide/troubleshooting.md#access-denied",
            Self::StandardAccount => {
                "docs/guide/troubleshooting.md#the-account-is-not-an-administrator"
            }
            Self::TaskRejected => {
                "docs/guide/troubleshooting.md#the-administrator-startup-task-cannot-be-created"
            }
            Self::AdminRepair => "docs/guide/troubleshooting.md#administrator-startup-needs-repair",
            Self::OtherOwner => {
                "docs/guide/troubleshooting.md#the-service-is-authorized-for-another-account"
            }
            Self::ForeignService => {
                "docs/guide/troubleshooting.md#a-service-with-the-same-name-is-not-from-argus"
            }
            Self::ServiceStart => {
                "docs/guide/settings/permissions.md#service-stopped-or-unable-to-start"
            }
            Self::ServiceDamaged => "docs/guide/settings/permissions.md#damaged-service",
            Self::ServiceUpdate => {
                "docs/guide/settings/permissions.md#starting-and-updating-the-service"
            }
            Self::SensorDevice => {
                "docs/guide/settings/kernel-sensors.md#troubleshooting-the-driver-and-device"
            }
            Self::TaskmgrConflict => "docs/guide/settings/task-manager.md#enabling-replacement",
            Self::TaskmgrRegistry => {
                "docs/guide/settings/task-manager.md#registry-operation-denied"
            }
            Self::TaskmgrBusy => "docs/guide/settings/task-manager.md#program-file-in-use",
        }
    }

    #[cfg(test)]
    pub fn url(self, homepage: &str) -> String {
        let (file, heading) = self.section().split_once('#').expect("missing heading");
        let page = file
            .strip_prefix("docs/")
            .expect("missing docs prefix")
            .trim_end_matches(".md");
        format!(
            "{}/en/docs/{page}/#{heading}",
            homepage.trim_end_matches('/')
        )
    }
}

/// A failure as the interface tells it, with the guide's section on resolving
/// it where there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guided {
    pub message: String,
    pub help: Option<Help>,
}

impl Guided {
    pub fn new(message: String, help: Option<Help>) -> Self {
        Self { message, help }
    }
}

impl From<String> for Guided {
    fn from(message: String) -> Self {
        Self {
            message,
            help: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Help;

    const HOME: &str = "https://argustask.com";

    #[test]
    fn every_section_has_a_unique_name_and_an_english_guide_link() {
        let mut names = std::collections::HashSet::new();
        for help in Help::ALL {
            assert!(names.insert(help.name()), "{help:?}");
            assert_eq!(Help::from_name(help.name()), Some(help));
            let url = help.url(HOME);
            assert!(url.starts_with(&format!("{HOME}/en/docs/guide/")));
            let (_, anchor) = url.split_once("/#").unwrap();
            assert!(!anchor.is_empty());
            assert!(
                anchor
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            );
        }
        assert_eq!(Help::from_name("guide"), None);
        assert_eq!(
            Help::ServiceDamaged.url(&format!("{HOME}/")),
            format!("{HOME}/en/docs/guide/settings/permissions/#damaged-service")
        );
    }
}
