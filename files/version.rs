//! Static build info for Arturia Jup 8 V4.

pub const BUILD_VERSION: &str  = "v2.1.25";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "7197cd8a8d17";
pub const BUILD_TIMESTAMP: u64 = 1745040495;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arturia Jup 8 V4", BUILD_VERSION, BUILD_CHANNEL)
}
