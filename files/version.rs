//! Static build info for Unfiltered Audio Fault.

pub const BUILD_VERSION: &str  = "v3.6.3";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "f2605d2890ca";
pub const BUILD_TIMESTAMP: u64 = 1740971416;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Unfiltered Audio Fault", BUILD_VERSION, BUILD_CHANNEL)
}
