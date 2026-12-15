//! Static build info for Eastwest Composer Cloud Plus.

pub const BUILD_VERSION: &str  = "v1.9.2";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "186df2e67af4";
pub const BUILD_TIMESTAMP: u64 = 1774276222;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Eastwest Composer Cloud Plus", BUILD_VERSION, BUILD_CHANNEL)
}
