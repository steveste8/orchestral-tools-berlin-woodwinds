//! Static build info for Orchestral Tools Berlin Woodwinds.

pub const BUILD_VERSION: &str  = "v2.5.24";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "e9c3cc3dca3d";
pub const BUILD_TIMESTAMP: u64 = 1776991734;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Orchestral Tools Berlin Woodwinds", BUILD_VERSION, BUILD_CHANNEL)
}
