// Only canonical vMAJOR.MINOR.PATCH releases from the upstream repository.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn version(s: &str) -> Option<[u32; 3]> {
    let mut parts = s.split('.');
    let mut result = [0; 3];
    for part in &mut result {
        let p = parts.next()?;
        *part = p.parse().ok()?;
        if part.to_string() != p {
            return None;
        }
    }
    parts.next().is_none().then_some(result)
}
pub fn newer(tag: &str, current: &str) -> Option<bool> {
    Some(version(tag.strip_prefix('v')?)? > version(current)?)
}
#[cfg(windows)]
#[derive(Default, Clone)]
pub enum State {
    #[default]
    Checking,
    Current,
    Quiet,
    Available(String),
    Downloading,
    Offline,
    Failed,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_only() {
        for name in [
            "v0.4.1-beta",
            "v2",
            "vv4.0.0",
            "v02.1.0",
            "v1.0.0/../../",
            "v0.4.1+test",
            "1.0.0",
        ] {
            assert_eq!(newer(name, VERSION), None);
        }
    }
    #[test]
    fn no_downgrade() {
        assert_eq!(newer("v0.10.0", "0.9.9"), Some(true));
        assert_eq!(newer("v0.4.0", "0.4.0"), Some(false));
        assert_eq!(newer("v0.3.9", "0.4.0"), Some(false));
        assert_eq!(newer("v1.0.0", "0.99.99"), Some(true));
    }
}

pub fn notify(tag: &str, seen: &str, manual: bool) -> bool {
    newer(tag, VERSION) == Some(true) && (manual || tag != seen)
}
#[test]
fn quiet_after_decline() {
    assert!(notify("v99.0.0", "", false));
    assert!(!notify("v99.0.0", "v99.0.0", false));
    assert!(notify("v99.0.0", "v99.0.0", true));
    assert!(notify("v99.0.1", "v99.0.0", false));
}
