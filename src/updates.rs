//! Self-update from GitHub releases, through fastframe-update.
//!
//! The crate checks for a newer release, refuses package-managed copies,
//! downloads and verifies the update against the publisher signature, and
//! hands it to a helper that installs it and rolls back if it does not start.
//! ZapReallyFast uses manual Debian updates.

pub use fastframe_update::{
    CHECK_INTERVAL, DownloadState, Installation, Kind, Prepared, Release, Source, Unsupported,
    Updater,
};
use fastframe_update::{ReqwestTransport, UpdateConfig};

/// Automatic updates are disabled until a signed release channel exists.
pub const ENABLED: bool = false;

pub const CONFIG: UpdateConfig = UpdateConfig::new(
    "ehstbr/ZapReallyFast",
    "ZapReallyFast",
    "zapreallyfast",
    env!("CARGO_PKG_VERSION"),
);

/// An updater on the proxy-aware reqwest client.
pub fn updater() -> anyhow::Result<Updater> {
    if !ENABLED {
        anyhow::bail!(
            "Automatic updates are disabled in this fork; install a verified package manually"
        );
    }
    crate::proxy::https_ready();
    let mut builder = reqwest::blocking::Client::builder();
    if let Some(proxy) = crate::proxy::reqwest_proxy() {
        builder = builder.proxy(proxy);
    }
    Ok(Updater::new(CONFIG, ReqwestTransport::new(builder)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_config_is_valid() {
        CONFIG.validate().unwrap();
        assert_eq!(CONFIG.current_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(CONFIG.slug, "zapreallyfast");
    }

    #[test]
    fn the_updater_is_disabled() {
        assert!(updater().is_err());
    }
}
