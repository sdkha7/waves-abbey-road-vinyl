//! Static build info for Waves Abbey Road Vinyl.

pub const BUILD_VERSION: &str  = "v4.2.20";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5fac6ec99755";
pub const BUILD_TIMESTAMP: u64 = 1713660936;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Abbey Road Vinyl", BUILD_VERSION, BUILD_CHANNEL)
}
