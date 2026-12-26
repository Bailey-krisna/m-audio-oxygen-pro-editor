//! Static build info for M Audio Oxygen Pro Editor.

pub const BUILD_VERSION: &str  = "v2.5.19";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5d37e52056f0";
pub const BUILD_TIMESTAMP: u64 = 1736083289;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "M Audio Oxygen Pro Editor", BUILD_VERSION, BUILD_CHANNEL)
}
