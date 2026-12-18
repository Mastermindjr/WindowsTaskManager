//! Session capabilities. A command-line selection never grants a Windows right.
//! A full exit discards it, including on an automatic launch at sign-in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Profile {
    Basic,
    Monitoring,
    Administration,
}

fn select<'a>(args: impl Iterator<Item = &'a str>) -> Profile {
    let mut choices = args.filter_map(|a| a.strip_prefix("--profile="));
    match (choices.next(), choices.next()) {
        (Some("monitoring"), None) => Profile::Monitoring,
        (Some("administration"), None) => Profile::Administration,
        _ => Profile::Basic,
    }
}

pub fn current() -> Profile {
    static PROFILE: std::sync::OnceLock<Profile> = std::sync::OnceLock::new();
    *PROFILE.get_or_init(|| {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        select(args.iter().filter_map(|s| s.to_str()))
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
        for args in [
            vec![],
            vec!["--profile=root"],
            vec!["--profile=administration", "--profile=monitoring"],
        ] {
            assert_eq!(select(args.into_iter()), Profile::Basic);
        }
        assert_eq!(
            select(["--profile=monitoring"].into_iter()),
            Profile::Monitoring
        );
        assert_eq!(
            select(["--profile=administration"].into_iter()),
            Profile::Administration
        );
    }
}
