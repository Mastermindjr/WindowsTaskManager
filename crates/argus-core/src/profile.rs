//! Session capabilities never grant Windows rights. The desktop resolves
//! the default before routing. Helper modes only see explicit choices.
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    #[default]
    Basic,
    Monitoring,
    Administration,
}
impl Profile {
    pub const ALL: [Self; 3] = [Self::Basic, Self::Monitoring, Self::Administration];
    pub fn name(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Monitoring => "monitoring",
            Self::Administration => "administration",
        }
    }
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
    pub fn argument(self) -> String {
        format!("--profile={}", self.name())
    }
}

pub fn resolve<'a>(args: impl Iterator<Item = &'a str>, saved: Profile) -> Profile {
    let mut choices = args.filter_map(|a| a.strip_prefix("--profile="));
    match (choices.next(), choices.next()) {
        (None, None) => saved,
        (Some(name), None) => Profile::parse(name).unwrap_or_default(),
        _ => Profile::Basic,
    }
}
static PROFILE: OnceLock<Profile> = OnceLock::new();
pub fn initialize(args: &[String], saved: Profile) {
    let _ = PROFILE.set(resolve(args.iter().skip(1).map(String::as_str), saved));
}
pub fn current() -> Profile {
    *PROFILE.get_or_init(|| {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        resolve(args.iter().filter_map(|s| s.to_str()), Profile::Basic)
    })
}

pub fn monitoring() -> bool {
    current() != Profile::Basic
}

pub fn administration() -> bool {
    current() == Profile::Administration
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ambiguous_and_unknown_profiles_fail_closed() {
        for p in Profile::ALL {
            assert_eq!(resolve(std::iter::empty(), p), p);
            assert_eq!(
                resolve([p.argument().as_str()].into_iter(), Profile::Administration),
                p
            );
        }
        assert_eq!(
            resolve(["--profile=unknown"].into_iter(), Profile::Administration),
            Profile::Basic
        );
        for args in [
            vec![],
            vec!["--profile=root"],
            vec!["--profile=administration", "--profile=monitoring"],
        ] {
            assert_eq!(resolve(args.into_iter(), Profile::Basic), Profile::Basic);
        }
        assert_eq!(
            resolve(
                ["--profile=monitoring"].into_iter(),
                Profile::Administration
            ),
            Profile::Monitoring
        );
        assert_eq!(
            resolve(["--profile=administration"].into_iter(), Profile::Basic),
            Profile::Administration
        );
    }
}
