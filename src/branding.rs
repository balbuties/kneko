//! Product identity for Kneko.
//!
//! Every user-visible or on-disk reference to the product identity comes from
//! this module. The UI never hard-codes the name either: it receives it through
//! the generated `/i18n.js` script (see `protocol.rs`), and locale strings use
//! the `{app}` placeholder.

/// Human-readable product name shown in the window title and UI.
pub const APP_NAME: &str = "Kneko";

/// Reverse-DNS application identifier (used for OS integration).
pub const APP_ID: &str = "io.github.balbuties.Kneko";

/// Scheme used for internal pages, e.g. `kneko://settings`.
pub const PROTOCOL_SCHEME: &str = "kneko";

/// Directory name used under the OS config/data directories.
pub const CONFIG_DIR_NAME: &str = "Kneko";

/// Organisation segment used by `directories::ProjectDirs` (macOS / Windows).
pub const ORGANIZATION: &str = "Kneko Project";

/// Qualifier segment used by `directories::ProjectDirs` (macOS bundle style).
pub const QUALIFIER: &str = "dev";

/// Application version, taken from `Cargo.toml`.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Whether this copy comes from the Microsoft Store, which updates and removes it (`--features store`).
pub const FROM_STORE: bool = cfg!(feature = "store");

/// Whether this project publishes releases that a copy can update to. Set it to `true` together with
/// the first release: until then nobody is asked, neither at start nor by a click.
const HAS_RELEASES: bool = false;

/// Whether this copy looks for new versions and installs them by itself.
pub const SELF_UPDATES: bool = HAS_RELEASES && !FROM_STORE;

/// Who updates this copy, for the pages: `"store"`, `"on"` (it does so itself) or `"off"`.
pub fn updates_mode() -> &'static str {
    if FROM_STORE {
        "store"
    } else if SELF_UPDATES {
        "on"
    } else {
        "off"
    }
}

/// Release codename shown on the About page and metadata.
pub const CODENAME: &str = "Mochi";

/// Compact human-facing version derived from a semver string:
/// `"1.0.0-beta.2"` -> `"1.0-b2"`, `"1.0.0-rc.1"` -> `"1.0-rc1"`,
/// `"1.0.0"` -> `"1.0"`, `"1.0.1"` -> `"1.0.1"`.
pub fn format_display_version(version: &str) -> String {
    let (core, pre) = match version.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (version, None),
    };
    let mut parts = core.split('.');
    let base = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(major), Some(minor), Some("0"), None) => format!("{major}.{minor}"),
        _ => core.to_string(),
    };
    let Some(pre) = pre.filter(|p| !p.is_empty()) else {
        return base;
    };
    let tag = if let Some(n) = pre.strip_prefix("beta.") {
        format!("b{n}")
    } else if pre == "beta" {
        "b".to_string()
    } else if let Some(n) = pre.strip_prefix("alpha.") {
        format!("a{n}")
    } else if pre == "alpha" {
        "a".to_string()
    } else if let Some(n) = pre.strip_prefix("rc.") {
        format!("rc{n}")
    } else {
        pre.to_string()
    };
    format!("{base}-{tag}")
}

/// Compact human-facing version derived dynamically from [`APP_VERSION`].
pub fn display_version() -> String {
    format_display_version(APP_VERSION)
}

/// Release channel name for `version` (`"Open Sea"` for pre-releases, `"Harbor"` for stable).
pub fn channel_name_for(version: &str) -> &'static str {
    if version.contains('-') { "Open Sea" } else { "Harbor" }
}

/// Release channel name derived dynamically from [`APP_VERSION`].
pub fn channel_name() -> &'static str {
    channel_name_for(APP_VERSION)
}

/// GitHub repository owner (used by the lightweight update checker and links).
pub const REPO_OWNER: &str = "balbuties";

/// GitHub repository name (used by the lightweight update checker and links).
pub const REPO_NAME: &str = "kneko";

/// Source repository URL.
pub const REPOSITORY_URL: &str = "https://github.com/balbuties/kneko";

/// The browser that this one was made from (MIT). Credited on the About page; never asked for updates.
pub const BASED_ON: &str = "Gunwale";

/// Where the code of [`BASED_ON`] is.
pub const BASED_ON_URL: &str = "https://github.com/Hansolox80/gunwale";

/// GitHub Releases API endpoint for checking the latest version.
pub fn releases_api_url() -> String {
    format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases/latest")
}

/// GitHub Releases API endpoint listing recent releases (including pre-releases).
pub fn releases_list_api_url() -> String {
    format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases?per_page=10")
}

/// Human-facing GitHub Releases page URL (`/latest` does not exist while there are only pre-releases).
pub fn releases_page_url() -> String {
    format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases")
}

/// License identifier shown on the About page.
pub const LICENSE: &str = "MIT";

/// Builds `"<scheme>://<host>"` for an internal page host such as `settings`.
pub fn internal_url(host: &str) -> String {
    format!("{PROTOCOL_SCHEME}://{host}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_url_uses_scheme_constant() {
        assert_eq!(internal_url("newtab"), format!("{PROTOCOL_SCHEME}://newtab"));
    }

    #[test]
    fn releases_urls_match_repo_constants() {
        assert_eq!(releases_api_url(), format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases/latest"));
        assert_eq!(
            releases_list_api_url(),
            format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases?per_page=10")
        );
        assert_eq!(REPOSITORY_URL, format!("https://github.com/{REPO_OWNER}/{REPO_NAME}"));
    }

    /// Two browsers with one of these in common would share a profile, a lock or an entry of the system.
    #[test]
    fn nothing_is_shared_with_the_original() {
        let original = BASED_ON.to_lowercase();
        let updates = [releases_api_url(), releases_list_api_url(), releases_page_url()];
        let ours = [APP_NAME, APP_ID, PROTOCOL_SCHEME, CONFIG_DIR_NAME, ORGANIZATION, REPO_NAME, REPOSITORY_URL];
        for text in ours.into_iter().chain(updates.iter().map(String::as_str)) {
            assert!(!text.to_lowercase().contains(&original), "{text}");
        }
        assert!(BASED_ON_URL.ends_with(&original));
    }

    #[test]
    fn display_version_formats_semver_variants() {
        assert_eq!(format_display_version("1.0.0-beta.2"), "1.0-b2");
        assert_eq!(format_display_version("1.0.0-rc.1"), "1.0-rc1");
        assert_eq!(format_display_version("1.0.0-alpha.3"), "1.0-a3");
        assert_eq!(format_display_version("1.0.0"), "1.0");
        assert_eq!(format_display_version("1.0.1"), "1.0.1");
        assert_eq!(format_display_version("1.1.0-beta.1"), "1.1-b1");
        assert_eq!(format_display_version("2.3.1-beta.4"), "2.3.1-b4");
        assert_eq!(display_version(), format_display_version(APP_VERSION));
    }

    #[test]
    fn channel_name_reflects_prerelease_state() {
        assert_eq!(channel_name_for("1.0.0-beta.2"), "Open Sea");
        assert_eq!(channel_name_for("1.0.0-rc.1"), "Open Sea");
        assert_eq!(channel_name_for("1.0.0"), "Harbor");
        assert_eq!(channel_name_for("1.0.1"), "Harbor");
        assert_eq!(channel_name(), channel_name_for(APP_VERSION));
        assert_eq!(CODENAME, "Mochi");
    }
}
