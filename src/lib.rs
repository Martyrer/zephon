//! Zephon: streams Windows system audio to AirPlay 2 receivers.
//!
//! The headless core is public: `settings`, `capture`, `level`, `discovery`, `session`,
//! `firewall`, `advice` and `autostart`, with `controller` between the core and the gpui-kit window in
//! the private `ui`. The executable (`src/main.rs`) only calls [`run`].

pub mod advice;
pub mod autostart;
pub mod capture;
pub mod controller;
pub mod discovery;
pub mod firewall;
pub mod level;
pub mod session;
pub mod settings;

mod cli;
mod logging;
mod single_instance;
mod ui;
mod winreg;

/// The executable's `main`: reads the process arguments, may exit the process (`--help`,
/// argument errors) and installs the global logger, so call it once and only from `main`.
#[doc(hidden)]
pub use cli::run;

/// The main window's title. A second launch finds the running copy's window by it.
pub const APP_TITLE: &str = "Zephon";

/// The version shown in the log, `--version` and the settings window: the Cargo.toml version,
/// plus the commit for a build that is not a release (see `build/version.rs`).
pub const VERSION: &str = env!("ZEPHON_VERSION");

#[cfg(test)]
#[path = "../build/version.rs"]
mod build_version;

#[cfg(test)]
mod version_tests {
    use super::build_version::app_version;

    #[test]
    fn a_release_commit_shows_the_plain_version() {
        assert_eq!(app_version("1.0.1", Some("v1.0.1-0-g780ceb5")), "1.0.1");
    }

    #[test]
    fn commits_after_the_last_tag_show_their_count_and_the_commit() {
        assert_eq!(
            app_version("1.0.1", Some("v1.0.0-3-g780ceb5")),
            "1.0.1+3.g780ceb5"
        );
        assert_eq!(
            app_version("1.0.1", Some("v1.0.1-1-gabc1234")),
            "1.0.1+1.gabc1234"
        );
    }

    #[test]
    fn uncommitted_changes_are_marked_even_on_a_release_commit() {
        assert_eq!(
            app_version("1.0.1", Some("v1.0.1-0-g780ceb5-dirty")),
            "1.0.1+0.g780ceb5.dirty"
        );
    }

    #[test]
    fn a_tag_with_a_hyphen_still_parses() {
        assert_eq!(
            app_version("1.1.0-beta", Some("v1.1.0-beta-2-g1234567")),
            "1.1.0-beta+2.g1234567"
        );
        assert_eq!(
            app_version("1.1.0-beta", Some("v1.1.0-beta-0-g1234567")),
            "1.1.0-beta"
        );
    }

    #[test]
    fn without_git_or_with_odd_output_the_plain_version() {
        assert_eq!(app_version("1.0.1", None), "1.0.1");
        assert_eq!(app_version("1.0.1", Some("garbage")), "1.0.1");
        assert_eq!(app_version("1.0.1", Some("v1.0.0-x-g780ceb5")), "1.0.1");
    }
}
